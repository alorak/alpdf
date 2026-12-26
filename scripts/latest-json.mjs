// Describes a release for the in-app updater: every package in the folder that
// has a signature next to it.
// Usage: node scripts/latest-json.mjs <version> <download url> <folder> [notes file]
import { readFileSync, readdirSync } from "node:fs";
import { join } from "node:path";

/** The updater looks for "{os}-{arch}-{bundle type}" first, then "{os}-{arch}". */
const PLATFORMS = [
  [".app.tar.gz", "darwin-aarch64"],
  ["-setup.exe", "windows-x86_64-nsis"],
  [".AppImage", "linux-x86_64-appimage"],
  [".deb", "linux-x86_64-deb"],
  [".rpm", "linux-x86_64-rpm"],
];

export function describe(version, downloadUrl, files, readSignature, notes = "") {
  if (!/^\d+\.\d+\.\d+$/.test(version || "") || !downloadUrl) {
    throw new Error("Usage: latest-json.mjs <version> <download url> <folder> [notes file]");
  }
  const platforms = {};
  for (const file of files) {
    const platform = PLATFORMS.find(([ending]) => file.endsWith(ending))?.[1];
    if (!platform || !files.includes(`${file}.sig`)) continue;
    if (platforms[platform]) throw new Error(`Two packages for ${platform}`);
    const signature = readSignature(`${file}.sig`).trim();
    if (!signature) throw new Error(`Empty update signature for ${file}`);
    platforms[platform] = { url: `${downloadUrl.replace(/\/$/, "")}/${encodeURIComponent(file)}`, signature };
  }
  // Older Windows and Linux versions only read the Mac entry to hear of a new version.
  if (!platforms["darwin-aarch64"]) throw new Error("The signed Mac update is missing");
  return { version, notes, pub_date: new Date().toISOString(), platforms };
}

if (import.meta.url === `file://${process.argv[1]}`) {
  const [version, downloadUrl, folder, notesFile] = process.argv.slice(2);
  if (!folder) throw new Error("Usage: latest-json.mjs <version> <download url> <folder> [notes file]");
  const manifest = describe(version, downloadUrl, readdirSync(folder),
    (file) => readFileSync(join(folder, file), "utf8"),
    notesFile ? readFileSync(notesFile, "utf8").trim() : "");
  console.log(JSON.stringify(manifest, null, 2));
}
