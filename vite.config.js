import { defineConfig, mergeConfig } from "vite";
import { resolve } from "node:path";
import web from "./web/vite.config.js";

const here = import.meta.dirname;

/** Browser wording that would be wrong inside the app. */
const wording = [
  ['<span class="brand-title">pdf<', '<span class="brand-title"><span class="brand-al">al</span><span class="brand-pdf">pdf</span><'],
  ['<h2><span>pdf</span>', '<h2><span>alpdf</span>'],
  ["bu tarayıcıda her workspace için ayrı saklanır. Tarayıcı verilerini silersen kaybolabilirler.",
    "bu uygulamada her workspace için ayrı saklanır. Uygulamayı kaldırmadan önce yedek al."],
  ["bu tarayıcıdan silinecek", "bu uygulamadan silinecek"],
  ["Tahmini tarayıcı kotası aynı origin'deki diğer uygulamaları ve depolama türlerini de içerir.",
    "İşletim sisteminin bu uygulamaya ayırdığı tahmini alan."],
  ["Tarayıcı depolama kotası", "Depolama kotası"],
  ["Tarayıcı kotası · tahmini", "Depolama kotası · tahmini"],
];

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
      return wording.reduce((text, [from, to]) => {
        if (!text.includes(from)) this.warn(`Wording not found in web/index.html: ${from}`);
        return text.replaceAll(from, to);
      }, stripped);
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
  server: { host: "127.0.0.1", port: 1420, strictPort: true, fs: { allow: [here] } },
  build: { outDir: resolve(here, "dist"), emptyOutDir: true, target: "safari17" },
}));
