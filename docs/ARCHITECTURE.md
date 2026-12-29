# Architecture

```
Windows clipboard
   │  change notification (AddClipboardFormatListener, no polling)
   ▼
clipboard/monitor.rs   listener thread → worker thread
   │  privacy check (platform.rs) → read with retries (capture.rs)
   ▼
core::history::prepare classify, hash, encode PNG + thumbnail (no lock held)
   ▼
core::Store            SQLite + FTS5, blob files, dedupe, retention
   ▲
commands.rs            the only interface for the UI
   ▲
Svelte UI              Library window and Quick Search window
```

The capture path does not depend on the UI: it emits `history-changed` and the
windows query again.

## Layout

```
desktop/
  src/                Svelte + TypeScript: components/, viewers/, routes/, lib/
  src-tauri/core/     Rust engine with no Tauri dependency (content_type,
                      history, diff, settings)
  src-tauri/src/      Tauri shell: windows, tray, shortcut, clipboard, commands
```

## Deviation from the proposed structure

`detection/`, `storage/`, `search/` and `processing/diff.rs` live in the
`copier-core` crate. It builds and tests on any OS without a window or a
clipboard. Search is a method on the store because it is a single SQL query.
`ocr.rs` and `audio.rs` will be added when those features exist.

## Storage

```
<data>/copier.db           metadata, text, full-text index, settings
<data>/blobs/images/       original pixels as lossless PNG
<data>/thumbnails/         320 px previews
```

- Schema version is `PRAGMA user_version`; append to `MIGRATIONS`, never edit
  a released entry.
- Identity is SHA-256 of the content, so copying again moves an entry to the top.
- Files are written before rows; startup removes orphans.
- A corrupt database is renamed aside, not deleted.
- `secure_delete` is on and clearing runs `VACUUM`.
- Copied files are stored as paths only.
- Pinned and collected entries are exempt from retention.

## Search

FTS5 with the trigram tokenizer gives substring matching, which suits code, URLs
and file names. Terms under three characters fall back to `LIKE` (ASCII
case-insensitive only). Ranking: exact match, prefix, pinned, recency. The test
suite checks 50,000 entries.

## Dependencies

| Dependency | Why | Licence |
| --- | --- | --- |
| Tauri 2 and plugins | Shell, shortcut, tray, dialogs | MIT/Apache-2.0 |
| arboard | Read and write text, images, file lists | MIT/Apache-2.0 |
| clipboard-master | Change notifications | BSL-1.0 |
| clipboard-win, windows-sys | Privacy formats, source app | BSL-1.0, MIT/Apache-2.0 |
| rusqlite (bundled SQLite) | Storage and FTS5 | MIT, public domain |
| image (PNG only), similar, sha2 | Thumbnails, Myers diff, identity | MIT/Apache-2.0 |
| Svelte, highlight.js | UI, syntax colours | MIT, BSD-3-Clause |
