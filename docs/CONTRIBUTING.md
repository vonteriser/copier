# Contributing

```sh
cd desktop/src-tauri && cargo test -p copier-core   # engine tests
cd desktop && npm run check                      # Svelte and TypeScript
cd desktop && npx tauri dev                      # run the app
```

- Keep `copier-core` free of UI and clipboard dependencies.
- The UI talks to the backend only through `lib/types.ts` `Backend`; a new
  command needs `tauri.ts`, `demo.ts` and `commands.rs`.
- Do not ship placeholder UI for features that do not work.
- Never add network calls without an explicit, documented user action.

## Releasing

Push a `v*` tag: GitHub Actions tests on Windows, builds the installer and
drafts a release. Bump the version in `tauri.conf.json` and both `Cargo.toml`
files first.

To refresh the website from a Linux cross-build:

```sh
cd desktop
export CARGO_TARGET_DIR=/tmp/copier-win
npx tauri build --runner cargo-xwin --target x86_64-pc-windows-msvc
python3 scripts/third-party.py
scripts/package-release.sh $CARGO_TARGET_DIR/x86_64-pc-windows-msvc/release
npm run build:demo
```

NSIS older than 3.09 needs `Include/Win/RestartManager.nsh` from the NSIS source.
