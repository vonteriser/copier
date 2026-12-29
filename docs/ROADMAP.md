# Roadmap

## Before calling it stable
- [ ] Manual pass on Windows 10 and 11: capture from Office, browsers,
      Explorer, Snipping Tool, a password manager; tray; shortcut conflict;
      start at sign-in; high-DPI; installer and uninstaller
- [ ] Code signing
- [ ] Idle CPU and memory measurements with a large history

## Phase 3, remaining
- [ ] Local OCR (evaluate Windows.Media.Ocr first: built in, no extra
      download; compare with Tesseract) and OCR search
- [ ] Visual image difference

## Phase 4, audio
- [ ] Playback, duration and metadata
- [ ] Waveform, region selection, trimming to a new file
- [ ] Silence detection and removal
- [ ] QUIETCUT integration: not yet evaluated. Its source, interface and
      licence are needed first.
- [ ] Decide on FFmpeg: size and LGPL/GPL obligations versus pure-Rust decoding

## Later
- [ ] Preserve HTML/RTF formatting
- [ ] Per-application exclusion list
- [ ] Optional paste-into-previous-window
- [ ] Encryption at rest
