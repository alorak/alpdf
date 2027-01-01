import test from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { wording } from "../src/wording.js";

test("every browser sentence the app rewords is still in the web page", () => {
  const page = readFileSync(new URL("../web/index.html", import.meta.url), "utf8");
  assert.ok(wording.length >= 4);
  for (const [from, to] of wording) {
    assert.ok(page.includes(from), `web/index.html no longer has: ${from}`);
    assert.notEqual(from, to);
  }
});
