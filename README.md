<p align="center">
  <img src="src-tauri/icons/icon.svg" width="96" alt="alpdf icon">
</p>

<h1 align="center">alpdf</h1>

<p align="center"><b>English</b> · <a href="README.tr.md">Türkçe</a></p>

<p align="center">
  A fast, simple and fully local PDF reader for macOS, Linux and Windows.<br>
  Your PDFs, bookmarks and highlights never leave your computer.
</p>

alpdf is the desktop version of the [alorak/pdf](https://github.com/alorak/pdf) web reader. Try it without installing: [alorak.github.io/pdf](https://alorak.github.io/pdf/)

<p align="center">
  <img src="docs/images/reader-en.png" width="860" alt="A PDF open in alpdf, with thumbnails, a highlighted line and search results">
</p>

## Features

- Vertical, horizontal or two-page reading, search, table of contents, thumbnails and presentation mode
- Bookmarks, text highlights, comments and a remembered reading position
- Save a copy of the PDF with its highlights and comments, readable in any PDF reader
- A separate **workspace** for every PDF, grouped into **collections**
- Build a new PDF from pages of different PDFs
- Dark theme and six languages: English, Turkish, German, Spanish, French and Italian
- Password-protected PDFs, clickable links and printing
- Open PDFs from the file manager with **Open With**
- Reach your last 5 PDFs and last 5 bookmarks from the tray icon
- Back up and restore the whole archive as a single file

<p align="center">
  <img src="docs/images/features-en.png" width="860" alt="Four screens of alpdf: the library with PDF previews, two pages side by side, bookmarks and highlights, and search in the dark theme">
</p>

## Installation

Download the package from [Releases](https://github.com/alorak/alpdf/releases).

| System | Package | Note |
| --- | --- | --- |
| **macOS** 14+, Apple Silicon | `.dmg` | If the first launch is blocked: **System Settings → Privacy & Security → Open Anyway** |
| **Linux** x86_64 | `.deb`, `.rpm`, `.AppImage` | Make the `.AppImage` executable first: `chmod +x alpdf_*.AppImage`. GNOME needs the AppIndicator extension to show the tray icon |
| **Windows** x86_64 | `-setup.exe` | The package is unsigned, so SmartScreen may show a warning |

New versions install themselves after you confirm. On Linux, installing a deb or rpm package asks for your computer's password. You can also check yourself: **Help → About → Check for updates**.

## Usage

A PDF opened from the file manager or with **File → Open PDF** gets its own workspace and never replaces another PDF. If the app already holds the same PDF, its workspace opens instead of a second copy.

A dropped PDF gets its own workspace too. The upload button in the side panel uses the workspace of its own row.

> [!WARNING]
> If that workspace already holds another PDF, the app asks first. If you confirm, that PDF is deleted together with its bookmarks and highlights.

On Linux and Windows, closing the window quits alpdf. On macOS the app keeps running, as Mac apps do; quit it from the menu, the menu bar icon or the shortcut below.

| Action | macOS | Linux / Windows |
| --- | --- | --- |
| Open PDF | <kbd>⌘O</kbd> | <kbd>Ctrl+O</kbd> |
| Search in the document | <kbd>⌘F</kbd> | <kbd>Ctrl+F</kbd> |
| Print | <kbd>⌘P</kbd> | <kbd>Ctrl+P</kbd> |
| PDF details | <kbd>⌘I</kbd> | <kbd>Ctrl+I</kbd> |
| Save PDF with highlights and comments | <kbd>⇧⌘S</kbd> | <kbd>Ctrl+Shift+S</kbd> |
| Library | <kbd>⇧⌘L</kbd> | <kbd>Ctrl+Shift+L</kbd> |
| Presentation mode | <kbd>⇧⌘P</kbd> | <kbd>Ctrl+Shift+P</kbd> |
| Zoom in / out | <kbd>⌘+</kbd> / <kbd>⌘-</kbd> | <kbd>Ctrl++</kbd> / <kbd>Ctrl+-</kbd> |
| Fit page / width | <kbd>⌘0</kbd> / <kbd>⌘1</kbd> | <kbd>Ctrl+0</kbd> / <kbd>Ctrl+1</kbd> |
| Full screen | <kbd>⌃⌘F</kbd> | <kbd>F11</kbd> |
| Reload | <kbd>⌘R</kbd> | <kbd>Ctrl+R</kbd> |
| Close window | <kbd>⌘W</kbd> | <kbd>Ctrl+W</kbd> |
| Quit | <kbd>⌘Q</kbd> | <kbd>Ctrl+Q</kbd> |

Move between pages with the arrow keys, <kbd>Page Up</kbd> / <kbd>Page Down</kbd>, <kbd>Home</kbd> and <kbd>End</kbd>. Choose the language and theme in the menu at the top left; the language follows your system at first, or is English if yours is not supported.

### Moving from the web version

The two archives are separate and do not sync. To move yours, use **Library → Back up everything** on the web and **Library → Restore backup** in the app. Restoring does not merge: it replaces everything stored in the app.

## Data and privacy

- A PDF you open from the file manager or with **File → Open PDF** stays where it is: the app stores only where it is and reads it from there. If the file changes, the app opens its new version; if you move or rename it, **Show where** finds it again. A PDF you drop on the window or add with the upload button is kept as a copy.
- Your PDFs are never sent anywhere. The only network request the app makes by itself is reading the latest version number from GitHub.
- PDF passwords are not saved. Backup files are **not encrypted**, so keep them somewhere safe.
- Deleting the archive folder deletes your data. Make a backup before removing the app.

| System | Archive folder |
| --- | --- |
| macOS | `~/Library/WebKit/com.alorak.alpdf` |
| Linux | `~/.local/share/com.alorak.alpdf` |
| Windows | `%LOCALAPPDATA%\com.alorak.alpdf` |

## Limits

- No OCR, and the contents of a PDF cannot be edited. Highlights and comments go into the PDF only in a copy you save with **File → Save PDF with Notes**; the file you opened does not change.
- Pages of password-protected PDFs cannot be exported to a new PDF.
- Up to 20 collections, 20 workspaces per collection, and per workspace 100 bookmarks, highlights and comments in total and 100 pages from other PDFs. When a collection is full, a PDF you open goes into the next one with room or into a new one.

## Development

You need Node.js 22+, stable Rust and [Tauri's system prerequisites](https://v2.tauri.app/start/prerequisites/).

```bash
git clone https://github.com/alorak/alpdf
cd alpdf
npm run setup    # installs the web submodule and dependencies
npm run dev      # opens the app in development mode
npm run build    # builds the packages for your system
```

Tests, code structure, packaging and releases: [docs/gelistirme.md](docs/gelistirme.md) (in Turkish)

## License

[MIT](LICENSE) © 2026 Ali Orhun Akkirman. Built with [Tauri](https://tauri.app), [PDF.js](https://github.com/mozilla/pdf.js) and [pdf-lib](https://github.com/Hopding/pdf-lib).
