import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { readFileBytes } from "../web/src/file-bytes.js";
import { showAbout } from "./about.js";
import { isOpenShortcut, windowsMenuAction } from "./shortcuts.js";
import "./titlebar.css";

// Desktop counterpart of web/src/platform.js; vite.config.js swaps them.

const CHUNK_BYTES = 4 * 1024 * 1024;
const isAndroid = navigator.userAgent.includes("Android");
const messageOf = (error) => (typeof error === "string" ? error : error?.message || String(error));

// titlebar.css: phones have no File menu to print from.
if (isAndroid) document.documentElement.classList.add("android");

/** The base64 text of a blob. Much faster than converting the bytes one by one. */
const base64 = (blob) => new Promise((resolve, reject) => {
  const reader = new FileReader();
  reader.onload = () => resolve(reader.result.slice(reader.result.indexOf(",") + 1));
  reader.onerror = () => reject(reader.error);
  reader.readAsDataURL(blob);
});

const writePart = isAndroid
  ? async (id, part) => invoke("save_write_text", { id, data: await base64(part) })
  : async (id, part) => invoke("save_write", await part.arrayBuffer(), { headers: { "save-id": String(id) } });

/** Fill a file that was begun natively, then let `finish` complete it. */
async function writeAll(id, blob, finish) {
  try {
    for (let offset = 0; offset < blob.size; offset += CHUNK_BYTES) {
      await writePart(id, blob.slice(offset, offset + CHUNK_BYTES));
    }
    await finish();
  } catch (error) {
    await invoke("save_cancel", { id }).catch(() => {});
    throw new Error(messageOf(error));
  }
}

/** Native save panel, then chunked writes so large backups never sit in memory twice. */
export async function saveFile(blob, fileName) {
  const id = await invoke("save_begin", { fileName }).catch((error) => { throw new Error(messageOf(error)); });
  if (id === null) return false;
  await writeAll(id, blob, () => invoke("save_finish", { id, size: blob.size }));
  return true;
}

/** Web links leave the app: they open in the default browser. */
export async function openExternalUrl(url) {
  await invoke("open_url", { url });
}

/** The system print panel with the untouched PDF: PDFKit on macOS, Poppler on Linux. */
async function printNatively({ blob, name, password }) {
  const headers = { "print-name": encodeURIComponent(name) };
  if (password !== null) headers["print-password"] = encodeURIComponent(password);
  await invoke("print_pdf", await readFileBytes(blob), { headers })
    .catch((error) => { throw new Error(messageOf(error)); });
}

/** The Android print screen, also with the untouched PDF. */
async function printWithAndroid({ blob, name, password }) {
  const id = await invoke("print_begin", { locked: password !== null })
    .catch((error) => { throw new Error(messageOf(error)); });
  await writeAll(id, blob, () => invoke("print_finish", { id, size: blob.size, name }));
}

/**
 * Windows: the PDF engine of the web view prints the untouched PDF from a frame
 * that nobody sees, so text stays sharp. A protected PDF would ask for its
 * password in that frame, so it is left to the page, which prints it from
 * rendered pages, and so is a file the engine did not take in time.
 */
function printWithWebView({ blob, password }) {
  if (password !== null) return Promise.resolve(false);
  return new Promise((resolve) => {
    const url = URL.createObjectURL(new Blob([blob], { type: "application/pdf" }));
    const frame = document.createElement("iframe");
    frame.className = "print-frame";
    frame.setAttribute("aria-hidden", "true");
    frame.tabIndex = -1;
    const cleanup = () => { frame.remove(); URL.revokeObjectURL(url); };
    const gaveUp = setTimeout(() => { cleanup(); resolve(false); }, 20000);
    frame.addEventListener("load", () => {
      // The viewer in the frame draws its first page a moment after the load.
      setTimeout(() => {
        clearTimeout(gaveUp);
        try {
          frame.contentWindow.focus();
          frame.contentWindow.print();
        } catch (error) {
          console.warn("The web view could not print the PDF:", error);
          cleanup();
          resolve(false);
          return;
        }
        // The dialog needs the frame until it closes, and the window gets the focus back then.
        window.addEventListener("focus", () => setTimeout(cleanup, 2000), { once: true });
        resolve(true);
      }, 1500);
    }, { once: true });
    frame.src = url;
    document.body.append(frame);
  });
}

const isMac = navigator.userAgent.includes("Mac OS X");
const isWindows = navigator.userAgent.includes("Windows");
const isLinux = navigator.userAgent.includes("Linux") && !isAndroid;

export const printPdf = isMac || isLinux ? printNatively : isAndroid ? printWithAndroid : isWindows ? printWithWebView : null;

/** The window frame and native dialogs follow the theme chosen in the page. */
export function publishTheme(choice) {
  if (isAndroid) return; // joinSystemBars() follows the page itself.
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

/** The bars above and below the page take its colour. A presentation hides them. */
function joinSystemBars() {
  const root = document.documentElement;
  const dark = matchMedia("(prefers-color-scheme: dark)");
  const paint = () => {
    // Canvas turns every CSS colour into the #rrggbb that Android understands.
    const canvas = document.createElement("canvas").getContext("2d");
    canvas.fillStyle = getComputedStyle(document.querySelector(".topbar")).backgroundColor;
    canvas.fillRect(0, 0, 1, 1);
    const [red, green, blue] = canvas.getImageData(0, 0, 1, 1).data;
    const color = `#${[red, green, blue].map((part) => part.toString(16).padStart(2, "0")).join("")}`;
    invoke("set_appearance", { dark: red + green + blue < 384, color })
      .catch((error) => console.warn("System bars failed:", error));
  };
  new MutationObserver(paint).observe(root, { attributes: true, attributeFilter: ["data-theme"] });
  dark.addEventListener("change", () => requestAnimationFrame(paint));
  paint();

  // The web view ends its own full screen at once, which would end the presentation too.
  const presentation = document.querySelector("#presentationMode");
  Object.defineProperty(presentation, "requestFullscreen", { value: null });
  new MutationObserver(() => {
    invoke("set_immersive", { on: !presentation.hidden }).catch((error) => console.warn("Full screen failed:", error));
  }).observe(presentation, { attributes: true, attributeFilter: ["hidden"] });
}

/** A PDF from another app. Android delivers it in parts, see read_opened_part.
 * A file with a link stays where it is: the archive stores only the link. */
async function openedFile({ id, name, link, modified }) {
  const parts = [];
  if (isAndroid) {
    for (;;) {
      const part = await invoke("read_opened_part", { id });
      if (!part.byteLength) break;
      parts.push(new Blob([part])); // The browser may keep blobs on the disk.
    }
  } else parts.push(await invoke("read_opened_file", { id }));
  const file = new File(parts, name, { type: "application/pdf", ...(modified ? { lastModified: modified } : {}) });
  if (link) file.pdfLink = { id: link };
  return file;
}

/** A linked PDF as it is now on the disk. */
export const readLinkedPdf = isAndroid ? null : async (id) => {
  try {
    const lastModified = await invoke("linked_file_modified", { id });
    return new File([await invoke("read_linked_file", { id })], "linked.pdf", { type: "application/pdf", lastModified });
  } catch (error) {
    throw Object.assign(new Error(messageOf(error)), { missing: messageOf(error) === "missing" });
  }
};

/** "Show where": the user picks the moved PDF, and its link follows it. */
export const locateLinkedPdf = isAndroid ? null : (id) => invoke("locate_linked_file", { id });

export const keepLinkedPdfs = isAndroid ? null : (ids) => invoke("keep_linked_files", { ids });

/** Menu entries that act on the window or the app instead of the page. */
const NATIVE_ACTIONS = new Set(["open", "close", "quit", "reload", "fullscreen"]);

let lastRecents = "";
export function publishRecents(recents) {
  if (isAndroid) return; // There is no tray.
  const next = JSON.stringify(recents);
  if (next === lastRecents) return;
  lastRecents = next;
  invoke("set_recents", { recents }).catch((error) => console.warn("Tray update failed:", error));
}

export function connectHost(actions) {
  // The archive must not be cleared to free up space. The web version offers a button for this.
  navigator.storage?.persist?.().catch((error) => console.warn("Storage protection failed:", error));
  if (isMac) joinTitleBar();
  if (isAndroid) {
    joinSystemBars();
    // Android may end an app that is not on the screen without any notice.
    document.addEventListener("visibilitychange", () => { if (document.hidden) void hostActions.flush(); });
  }
  // One at a time: selecting several files in Finder delivers them together.
  let queue = Promise.resolve();
  const openPending = () => {
    queue = queue.then(async () => {
      for (const opened of await invoke("take_opened_files")) {
        await actions.openExternalPdf(await openedFile(opened)); // Never replaces a PDF that is already there.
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
    "save-pdf": actions.savePdf,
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
  const menuAction = isAndroid ? () => null : isWindows ? windowsMenuAction : (event) => (isOpenShortcut(event) ? "open" : null);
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
