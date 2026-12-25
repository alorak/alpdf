import "./about.css";

// Help → About. Only the desktop app has this window, so its texts live here
// and not in web/src/locales. The language is the one the page was loaded in.

const TEXTS = {
  en: {
    eyebrow: "ABOUT", version: "Version", close: "Close",
    check: "Check for updates", checking: "Checking…",
    product: "A fast, simple PDF reader that works entirely on your computer. Read, search and print PDFs, keep bookmarks and highlights, and build a new PDF from pages of others. Your files never leave your computer.",
    source: "Source code", sourceText: "alpdf is open source under the MIT License. New versions, the source code and a place to report problems or suggest ideas are on GitHub.",
    site: "Website", siteText: "alpdf is an ALORAK project. alorak.com is an open collection of games, tools, education and science projects.",
  },
  tr: {
    eyebrow: "HAKKINDA", version: "Sürüm", close: "Kapat",
    check: "Güncellemeleri denetle", checking: "Denetleniyor…",
    product: "Tamamen bilgisayarında çalışan hızlı ve sade bir PDF okuyucu. PDF'leri oku, ara ve yazdır; yer imi ve vurgu ekle; farklı PDF'lerin sayfalarından yeni bir PDF oluştur. Dosyaların bilgisayarından çıkmaz.",
    source: "Kaynak kodu", sourceText: "alpdf, MIT lisanslı açık kaynak bir uygulamadır. Yeni sürümler ve kaynak kodu GitHub'dadır; sorun bildirmek veya öneri yazmak için de orayı kullanabilirsin.",
    site: "Web sitesi", siteText: "alpdf bir ALORAK projesidir. alorak.com; oyun, araç, eğitim ve bilim projelerinden oluşan açık bir koleksiyondur.",
  },
  de: {
    eyebrow: "INFO", version: "Version", close: "Schließen",
    check: "Nach Updates suchen", checking: "Wird gesucht …",
    product: "Ein schneller, schlichter PDF-Reader, der vollständig auf deinem Computer läuft. Lies, durchsuche und drucke PDFs, setze Lesezeichen und Markierungen und erstelle aus Seiten anderer PDFs eine neue. Deine Dateien verlassen deinen Computer nie.",
    source: "Quellcode", sourceText: "alpdf ist Open Source unter der MIT-Lizenz. Neue Versionen und den Quellcode findest du auf GitHub; dort kannst du auch Probleme melden oder Ideen vorschlagen.",
    site: "Website", siteText: "alpdf ist ein Projekt von ALORAK. alorak.com ist eine offene Sammlung von Spielen, Werkzeugen, Bildungs- und Wissenschaftsprojekten.",
  },
  es: {
    eyebrow: "ACERCA DE", version: "Versión", close: "Cerrar",
    check: "Buscar actualizaciones", checking: "Buscando…",
    product: "Un lector de PDF rápido y sencillo que funciona por completo en tu equipo. Lee, busca e imprime PDF, guarda marcadores y resaltados, y crea un PDF nuevo con páginas de otros. Tus archivos nunca salen de tu equipo.",
    source: "Código fuente", sourceText: "alpdf es de código abierto con licencia MIT. En GitHub están las versiones nuevas y el código fuente, y también puedes informar de problemas o proponer ideas.",
    site: "Sitio web", siteText: "alpdf es un proyecto de ALORAK. alorak.com es una colección abierta de juegos, herramientas y proyectos de educación y ciencia.",
  },
  fr: {
    eyebrow: "À PROPOS", version: "Version", close: "Fermer",
    check: "Rechercher les mises à jour", checking: "Recherche…",
    product: "Un lecteur PDF rapide et simple qui fonctionne entièrement sur votre ordinateur. Lisez, recherchez et imprimez des PDF, ajoutez des signets et des surlignages, et créez un PDF à partir de pages d’autres fichiers. Vos fichiers ne quittent jamais votre ordinateur.",
    source: "Code source", sourceText: "alpdf est un logiciel libre sous licence MIT. Les nouvelles versions et le code source sont sur GitHub, où vous pouvez aussi signaler un problème ou proposer une idée.",
    site: "Site web", siteText: "alpdf est un projet ALORAK. alorak.com est une collection ouverte de jeux, d’outils et de projets éducatifs et scientifiques.",
  },
  it: {
    eyebrow: "INFORMAZIONI", version: "Versione", close: "Chiudi",
    check: "Verifica aggiornamenti", checking: "Verifica in corso…",
    product: "Un lettore PDF veloce e semplice che funziona interamente sul tuo computer. Leggi, cerca e stampa PDF, aggiungi segnalibri ed evidenziazioni e crea un nuovo PDF con pagine di altri. I tuoi file non lasciano mai il computer.",
    source: "Codice sorgente", sourceText: "alpdf è open source con licenza MIT. Su GitHub trovi le nuove versioni e il codice sorgente, e puoi segnalare problemi o proporre idee.",
    site: "Sito web", siteText: "alpdf è un progetto ALORAK. alorak.com è una raccolta aperta di giochi, strumenti e progetti di educazione e scienza.",
  },
};

const element = (tag, properties, ...children) => {
  const node = Object.assign(document.createElement(tag), properties);
  node.append(...children);
  return node;
};

let dialog = null;

/**
 * @param openUrl opens an address in the default browser
 * @param checkUpdates resolves when the check has shown its result; missing in builds without updates
 */
export function showAbout(version, openUrl, checkUpdates) {
  if (dialog?.open) return;
  dialog ??= build(version, openUrl, checkUpdates);
  dialog.showModal();
}

function build(version, openUrl, checkUpdates) {
  const text = TEXTS[window.pdfLanguage.current] ?? TEXTS.en;
  const link = (label, url) => {
    const anchor = element("a", { href: url, textContent: label });
    anchor.addEventListener("click", (event) => {
      event.preventDefault();
      openUrl(url).catch((error) => console.warn("Opening a link failed:", error));
    });
    return anchor;
  };
  const close = element("button", { type: "button", className: "icon-button", textContent: "✕", ariaLabel: text.close });
  const check = element("button", { type: "button", className: "secondary-button about-update", textContent: text.check, hidden: !checkUpdates });
  check.addEventListener("click", async () => {
    check.disabled = true;
    check.textContent = text.checking;
    try { await checkUpdates(); } catch (error) { console.warn("Update check failed:", error); }
    check.disabled = false;
    check.textContent = text.check;
  });
  const built = element("dialog", { className: "settings-dialog about-dialog" },
    element("div", { className: "dialog-top" },
      element("div", {},
        element("span", { className: "eyebrow", textContent: text.eyebrow }),
        element("h2", { id: "aboutTitle", textContent: "alpdf" }),
        element("small", { textContent: `${text.version} ${version}` })),
      close),
    check,
    element("p", { textContent: text.product }),
    element("h3", { textContent: text.source }),
    element("p", { textContent: text.sourceText }),
    link("github.com/alorak/alpdf", "https://github.com/alorak/alpdf"),
    element("h3", { textContent: text.site }),
    element("p", { textContent: text.siteText }),
    // Without www the site has no valid certificate.
    link("alorak.com", "https://www.alorak.com"));
  built.setAttribute("aria-labelledby", "aboutTitle");
  close.addEventListener("click", () => built.close());
  document.body.append(built);
  return built;
}
