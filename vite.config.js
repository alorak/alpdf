import { defineConfig, mergeConfig } from "vite";
import { resolve } from "node:path";
import web from "./web/vite.config.js";

const here = import.meta.dirname;
const legacyPdfjs = resolve(here, "web/node_modules/pdfjs-dist/legacy/build");

/** Swap the browser host module of alorak/pdf for the Tauri one. */
function desktopPlatform() {
  let replaced = false;
  return {
    name: "alpdf-desktop-platform",
    enforce: "pre",
    resolveId(source, importer) {
      if (source !== "./platform.js" || !importer?.split("?")[0].endsWith("/web/src/main.js")) return null;
      replaced = true;
      return resolve(here, "src/platform.js");
    },
    // The CSP lives in tauri.conf.json: the app also needs Tauri's ipc: scheme.
    transformIndexHtml(html) {
      const stripped = html.replace(/\s*<meta http-equiv="Content-Security-Policy"[^>]*>/, "");
      if (stripped === html) throw new Error("web/index.html no longer contains the CSP meta tag.");
      return stripped;
    },
    generateBundle() {
      if (!replaced) throw new Error("web/src/main.js no longer imports ./platform.js; desktop features would be missing.");
    },
  };
}

export default defineConfig(mergeConfig(web, {
  root: resolve(here, "web"),
  base: "/",
  clearScreen: false,
  plugins: [desktopPlatform()],
  resolve: {
    alias: [
      // The modern PDF.js build needs APIs such as Math.sumPrecise that the
      // system WebKit of older macOS releases lacks. The legacy build ships them.
      { find: /^pdfjs-dist$/, replacement: resolve(legacyPdfjs, "pdf.min.mjs") },
      { find: /^pdfjs-dist\/build\/pdf\.worker\.min\.mjs$/, replacement: resolve(legacyPdfjs, "pdf.worker.min.mjs") },
    ],
  },
  server: { host: "127.0.0.1", port: 1420, strictPort: true, fs: { allow: [here] } },
  build: { outDir: resolve(here, "dist"), emptyOutDir: true, target: "safari17" },
}));
