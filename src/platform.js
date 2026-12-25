import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";

// Desktop counterpart of web/src/platform.js; vite.config.js swaps them.

const CHUNK_BYTES = 4 * 1024 * 1024;
const messageOf = (error) => (typeof error === "string" ? error : error?.message || String(error));

/** Native save panel, then chunked writes so large backups never sit in memory twice. */
export async function saveFile(blob, fileName) {
  const id = await invoke("save_begin", { fileName }).catch((error) => { throw new Error(messageOf(error)); });
  if (id === null) return false;
  try {
    for (let offset = 0; offset < blob.size; offset += CHUNK_BYTES) {
      const bytes = await blob.slice(offset, offset + CHUNK_BYTES).arrayBuffer();
      await invoke("save_write", bytes, { headers: { "save-id": String(id) } });
    }
    await invoke("save_finish", { id, size: blob.size });
    return true;
  } catch (error) {
    await invoke("save_cancel", { id }).catch(() => {});
    throw new Error(messageOf(error));
  }
}

let lastRecents = "";
export function publishRecents(recents) {
  const next = JSON.stringify(recents);
  if (next === lastRecents) return;
  lastRecents = next;
  invoke("set_recents", { recents }).catch((error) => console.warn("Tray update failed:", error));
}

export function connectHost(actions) {
  // One at a time: selecting several files in Finder delivers them together.
  let queue = Promise.resolve();
  const openPending = () => {
    queue = queue.then(async () => {
      for (const { id, name, external } of await invoke("take_opened_files")) {
        const file = new File([await invoke("read_opened_file", { id })], name, { type: "application/pdf" });
        await (external ? actions.openExternalPdf(file) : actions.openPdf(file));
      }
    }).catch((error) => console.warn("Opening a file from the system failed:", error));
  };
  const hostActions = {
    "open-files": openPending,
    "recent-pdf": actions.openRecentPdf,
    "bookmark": actions.openBookmark,
    "library": actions.toggleLibrary,
    "search": actions.search,
    "zoom-in": actions.zoomIn,
    "zoom-out": actions.zoomOut,
    "fit-page": actions.fitPage,
    "fit-width": actions.fitWidth,
    "presentation": actions.presentation,
    "backup": actions.backup,
    "quit": async () => {
      try { await actions.flush(); } catch (error) { console.warn("Final save failed:", error); }
      await invoke("quit_now");
    },
  };
  listen("host-action", ({ payload }) => hostActions[payload.action]?.(payload.data))
    // Files that launched the app arrived before this listener existed.
    .then(openPending);
}
