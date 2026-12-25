// Describes a release for the in-app updater.
// Usage: node scripts/latest-json.mjs <version> <archive url> <signature file> [notes file]
import { readFileSync } from "node:fs";

const [version, url, signatureFile, notesFile] = process.argv.slice(2);
if (!/^\d+\.\d+\.\d+$/.test(version || "") || !url || !signatureFile) {
  throw new Error("Usage: latest-json.mjs <version> <archive url> <signature file> [notes file]");
}
const signature = readFileSync(signatureFile, "utf8").trim();
if (!signature) throw new Error("Empty update signature");
// One universal archive serves both processor types.
const platform = { url, signature };
console.log(JSON.stringify({
  version,
  notes: notesFile ? readFileSync(notesFile, "utf8").trim() : "",
  pub_date: new Date().toISOString(),
  platforms: { "darwin-aarch64": platform, "darwin-x86_64": platform },
}, null, 2));
