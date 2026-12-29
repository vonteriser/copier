# COPIER

An offline clipboard workspace for Windows 10 and 11. Copy as usual with Ctrl+C;
press **Alt+Shift+V** to search everything you have copied.

No account, no cloud, no telemetry.

## Status: 0.1.0, early release

| Area | State |
| --- | --- |
| Capture of text, links, code, images, file references | Working |
| SQLite history, duplicate handling, retention, clear history | Working |
| Quick Search, global shortcut, keyboard navigation | Working |
| Library: filters, pin, collections, bulk delete, export image | Working |
| Code highlighting, line diff (split and unified), side-by-side images | Working |
| Tray, pause capture, start at sign-in, portable mode | Built; tray menu and sign-in start not yet verified |
| OCR, visual image difference | Not started |
| Audio playback, waveform, trimming, silence removal | Not started |

**Testing so far.** The application has been driven end to end on Linux (X11).
The engine tests and the Windows clipboard code pass as Windows executables
under Wine 8, and the installer installs and
uninstalls cleanly there. **It has not yet been run on real Windows.** Treat 0.1.0 as a beta.

## Install

Download the installer or portable zip from the project website or GitHub
Releases. The binaries are not code-signed, so Windows SmartScreen will warn
("More info" then "Run anyway"). Verify the file against `SHA256SUMS.txt`.
COPIER uses Microsoft's WebView2 runtime, present on Windows 11 and most
Windows 10 machines; the installer downloads it if it is missing.

## Using it

| Key | Action |
| --- | --- |
| Alt+Shift+V | Open or close Quick Search (configurable) |
| ↑ ↓ / PageUp PageDown | Move |
| Enter | Copy the selected entry, then paste with Ctrl+V |
| Ctrl+Enter | Open the library (from Quick Search) |
| Esc | Close Quick Search |
| Ctrl+F or / | Focus search in the library |
| Ctrl+P | Pin or unpin |
| Ctrl+click, Shift+click | Select several; two of a kind can be compared |

## Privacy

History lives in `%LOCALAPPDATA%\app.copier.desktop` (or `data\` in portable
mode). Content marked private by password managers is not recorded. The database
is **not encrypted**: anyone with access to your Windows account can read it.
Rich formatting (HTML/RTF) is not preserved; plain text is kept exactly.

## Build from source

Requirements on Windows: Rust (stable), Node 22, and the Microsoft C++ Build Tools.

```sh
cd desktop
npm ci
npx tauri dev      # run
npx tauri build    # installer in src-tauri/target/release/bundle/nsis
```

See [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md),
[docs/ROADMAP.md](docs/ROADMAP.md) and
[docs/CONTRIBUTING.md](docs/CONTRIBUTING.md).

The repository root is also the download website (Next.js); the application
itself is in `desktop/`.

MIT licensed.
