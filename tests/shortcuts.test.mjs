import test from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { windowsMenuAction } from "../src/shortcuts.js";

const press = (key, keyCode, modifiers = "ctrl") => windowsMenuAction({
  key, keyCode,
  ctrlKey: modifiers.includes("ctrl"), shiftKey: modifiers.includes("shift"),
  altKey: modifiers.includes("alt"), metaKey: modifiers.includes("meta"),
});

test("every shortcut in the menu works on Windows", () => {
  const menu = readFileSync(new URL("../src-tauri/src/menu.rs", import.meta.url), "utf8");
  const shortcuts = [...menu.matchAll(/item\(\s*"([\w-]+)",\s*t\("[^"]*"\),\s*Some\("([^"]+)"\)/g)];
  assert.ok(shortcuts.length >= 13, `only ${shortcuts.length} found`);
  for (const [, id, keys] of shortcuts) {
    if (id === "open") continue; // The page handles it on every system.
    const parts = keys.split("+");
    const key = parts.pop();
    const code = key === "F11" ? 122 : { "=": 187, "-": 189 }[key] ?? key.charCodeAt(0);
    const modifiers = parts.join(" ").toLowerCase().replace("cmdorctrl", "ctrl");
    assert.equal(press(key, code, modifiers), id, keys);
  }
});

test("letters and digits work on Turkish and French keyboards", () => {
  assert.equal(press("ı", 73), "pdf-info");
  assert.equal(press("à", 48), "fit-page");
  assert.equal(press("=", 48, "ctrl shift"), "zoom-in"); // Turkish Q: Shift+0
  assert.equal(press("+", 52, "ctrl shift"), "zoom-in"); // Turkish Q: Shift+4
});

test("typing and other combinations are left alone", () => {
  for (const [key, code, modifiers] of [
    ["l", 76, ""], ["-", 189, ""], ["L", 76, "shift"], ["l", 76, "ctrl"], ["c", 67, "ctrl"],
    ["@", 81, "ctrl alt"], ["w", 87, "ctrl alt"], ["w", 87, "meta"], ["F11", 122, "shift"], ["o", 79, "ctrl"],
  ]) assert.equal(press(key, code, modifiers), null, `${modifiers} ${key}`);
});
