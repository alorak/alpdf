// While the page has the focus on Windows, WebView2 keeps the menu shortcuts of
// src-tauri/src/menu.rs to itself, so the page has to recognize them.

/** By virtual key code, which is what a menu uses too: on a Turkish keyboard
 * the I key types "ı", and on a French one the digits need Shift. */
const BY_CODE = {
  "48": "fit-page", // 0
  "49": "fit-width", // 1
  "70": "search", // F
  "73": "pdf-info", // I
  "79": "open", // O
  "80": "print", // P
  "81": "quit", // Q
  "82": "reload", // R
  "87": "close", // W
  "shift+76": "library", // L
  "shift+80": "presentation", // P
  "shift+83": "save-pdf", // S
};
// These keys move between layouts, so go by what they type.
const BY_CHARACTER = { "=": "zoom-in", "+": "zoom-in", "-": "zoom-out" };

/** The page has its own Ctrl+O and ⌘O, which replaces the PDF of the active
 * workspace. In the app they have to do what the menu entry does. */
export function isOpenShortcut(event) {
  return event.ctrlKey !== event.metaKey && !event.altKey && !event.shiftKey && event.key.toLowerCase() === "o";
}

/** The menu entry a key press stands for on Windows, or null. */
export function windowsMenuAction(event) {
  // AltGr reports Ctrl and Alt together.
  if (event.altKey || event.metaKey) return null;
  if (!event.ctrlKey) return event.keyCode === 122 && !event.shiftKey ? "fullscreen" : null; // F11
  return BY_CHARACTER[event.key] ?? BY_CODE[(event.shiftKey ? "shift+" : "") + event.keyCode] ?? null;
}
