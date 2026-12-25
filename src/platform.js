import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { readFileBytes } from "../web/src/file-bytes.js";
import { showAbout } from "./about.js";
import { isOpenShortcut, windowsMenuAction } from "./shortcuts.js";
import "./titlebar.css";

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

/** Web links leave the app: they open in the default browser. */
export async function openExternalUrl(url) {
  await invoke("open_url", { url });
}

/** The macOS print panel, with the untouched PDF. */
async function printWithPdfKit({ blob, name, password }) {
  const headers = { "print-name": encodeURIComponent(name) };
  if (password !== null) headers["print-password"] = encodeURIComponent(password);
  await invoke("print_pdf", await readFileBytes(blob), { headers })
    .catch((error) => { throw new Error(messageOf(error)); });
}

const isMac = navigator.userAgent.includes("Mac OS X");
const isWindows = navigator.userAgent.includes("Windows");

// Other systems print rendered pages through the web view's own print dialog.
export const printPdf = isMac ? printWithPdfKit : null;

/** The window frame and native dialogs follow the theme chosen in the page. */
export function publishTheme(choice) {
  invoke("set_theme", { choice }).catch((error) => console.warn("Window theme failed:", error));
}

/** Menus, tray and native dialogs use the language of the page. */
export function publishLanguage(language) {
  invoke("set_language", { language }).catch((error) => console.warn("Menu language failed:", error));
}

/** The toolbar doubles as the macOS title bar: it moves the window and leaves
 * room for the window buttons, which are hidden in full screen. */
function joinTitleBar() {
  document.querySelector(".topbar").dataset.tauriDragRegion = "deep";
  const update = async () => {
    const fullscreen = await invoke("is_fullscreen").catch(() => false);
    document.documentElement.classList.toggle("window-buttons", !fullscreen);
  };
  let settled;
  window.addEventListener("resize", () => {
    void update();
    // Leaving full screen is only reported once its animation has ended.
    clearTimeout(settled);
    settled = setTimeout(update, 1000);
  });
  void update();
}

/** Menu entries that act on the window or the app instead of the page. */
const NATIVE_ACTIONS = new Set(["open", "close", "quit", "reload", "fullscreen"]);

let lastRecents = "";
export function publishRecents(recents) {
  const next = JSON.stringify(recents);
  if (next === lastRecents) return;
  lastRecents = next;
  invoke("set_recents", { recents }).catch((error) => console.warn("Tray update failed:", error));
}

export function connectHost(actions) {
  // The archive must not be cleared to free up space. The web version offers a button for this.
  navigator.storage?.persist?.().catch((error) => console.warn("Storage protection failed:", error));
  if (isMac) joinTitleBar();
  // One at a time: selecting several files in Finder delivers them together.
  let queue = Promise.resolve();
  const openPending = () => {
    queue = queue.then(async () => {
      for (const { id, name } of await invoke("take_opened_files")) {
        const file = new File([await invoke("read_opened_file", { id })], name, { type: "application/pdf" });
        await actions.openExternalPdf(file); // Never replaces a PDF that is already there.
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
    "print": actions.print,
    "pdf-info": actions.pdfInfo,
    "about": ({ version, updates }) => showAbout(version, openExternalUrl, updates && (() => invoke("check_for_updates"))),
    "notify": actions.notify,
    "flush": () => actions.flush().catch((error) => console.warn("Save before reload failed:", error)),
    "restart": async () => {
      try { await actions.flush(); } catch (error) { console.warn("Final save failed:", error); }
      await invoke("restart_now");
    },
    "quit": async () => {
      try { await actions.flush(); } catch (error) { console.warn("Final save failed:", error); }
      await invoke("quit_now");
    },
  };
  // Ahead of the page, so that every shortcut does what its menu entry does.
  const menuAction = isWindows ? windowsMenuAction : (event) => (isOpenShortcut(event) ? "open" : null);
  window.addEventListener("keydown", (event) => {
    const action = menuAction(event);
    if (!action) return;
    event.preventDefault();
    event.stopImmediatePropagation();
    // A held key must not flip the library or full screen back and forth.
    if (event.repeat && !action.startsWith("zoom-")) return;
    if (NATIVE_ACTIONS.has(action)) {
      invoke("menu_action", { action }).catch((error) => console.warn("Menu shortcut failed:", error));
    } else {
      hostActions[action]();
    }
  }, true);
  // The menu shortcut is ⌘=, which is a different key on Turkish and other
  // layouts. ⌘+ only gets here when the menu did not take it.
  window.addEventListener("keydown", (event) => {
    if ((event.metaKey || event.ctrlKey) && !event.altKey && event.key === "+") {
      event.preventDefault();
      actions.zoomIn();
    }
  });
  listen("host-action", ({ payload }) => hostActions[payload.action]?.(payload.data))
    // Files that launched the app arrived before this listener existed.
    .then(openPending);
}
