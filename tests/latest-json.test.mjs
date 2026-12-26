import test from "node:test";
import assert from "node:assert/strict";
import { describe } from "../scripts/latest-json.mjs";

const url = "https://github.com/alorak/alpdf/releases/download/v1.2.3";
const files = [
  "alpdf.app.tar.gz", "alpdf.app.tar.gz.sig", "alpdf_1.2.3_aarch64.dmg",
  "alpdf_1.2.3_x64-setup.exe", "alpdf_1.2.3_x64-setup.exe.sig",
  "alpdf_1.2.3_amd64.AppImage", "alpdf_1.2.3_amd64.AppImage.sig",
  "alpdf_1.2.3_amd64.deb", "alpdf_1.2.3_amd64.deb.sig",
  "alpdf-1.2.3-1.x86_64.rpm",
];

test("every signed package becomes an update for its system", () => {
  const manifest = describe("1.2.3", url, files, (file) => `sig of ${file}\n`);
  assert.deepEqual(Object.keys(manifest.platforms).sort(),
    ["darwin-aarch64", "linux-x86_64-appimage", "linux-x86_64-deb", "windows-x86_64-nsis"]);
  assert.deepEqual(manifest.platforms["windows-x86_64-nsis"], {
    url: `${url}/alpdf_1.2.3_x64-setup.exe`, signature: "sig of alpdf_1.2.3_x64-setup.exe.sig",
  });
});

test("a release without the signed Mac update is refused", () => {
  assert.throws(() => describe("1.2.3", url, files.slice(3), () => "sig"), /Mac/);
  assert.throws(() => describe("1.2.3", url, files, () => " "), /Empty/);
  assert.throws(() => describe("v1.2.3", url, files, () => "sig"), /Usage/);
});
