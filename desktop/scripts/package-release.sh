#!/usr/bin/env bash
# Assembles the website's downloads from a finished Windows build.
#   desktop/scripts/package-release.sh <cargo-target-dir>/x86_64-pc-windows-msvc/release
set -euo pipefail
desktop="$(cd "$(dirname "$0")/.." && pwd)"
repo="$(dirname "$desktop")"
build="${1:?usage: package-release.sh <release build directory>}"
version="$(python3 -c "import json;print(json.load(open('$desktop/src-tauri/tauri.conf.json'))['version'])")"
out="$repo/public/downloads"
stage="$(mktemp -d)"
trap 'rm -rf "$stage"' EXIT
rm -rf "$out" && mkdir -p "$out" "$stage/COPIER"

cp "$build/bundle/nsis/COPIER_${version}_x64-setup.exe" "$out/"
cp "$build/copier.exe" "$repo/LICENSE" "$desktop/THIRD_PARTY_LICENSES.txt" "$stage/COPIER/"
printf 'This file makes COPIER keep its history in the "data" folder next to copier.exe.\r\nDelete it to use %%LOCALAPPDATA%% instead.\r\n' > "$stage/COPIER/portable.txt"
(cd "$stage" && zip -qr "$out/COPIER_${version}_x64-portable.zip" COPIER)
(cd "$repo" && zip -qr "$out/COPIER-${version}-source.zip" README.md LICENSE .gitignore .github docs desktop \
    -x '*/node_modules/*' 'desktop/dist/*' 'desktop/src-tauri/gen/*' '*/target/*')

(cd "$out" && sha256sum COPIER* > SHA256SUMS.txt)
python3 - "$out" "$version" <<'EOF'
import json, os, sys, datetime
out, version = sys.argv[1:]
sums = {n: h for h, n in (l.split() for l in open(f"{out}/SHA256SUMS.txt"))}
files = {key: {"name": n, "bytes": os.path.getsize(f"{out}/{n}"), "sha256": sums[n]} for key, n in [
    ("installer", f"COPIER_{version}_x64-setup.exe"),
    ("portable", f"COPIER_{version}_x64-portable.zip"),
    ("source", f"COPIER-{version}-source.zip")]}
json.dump({"version": version, "built": datetime.date.today().isoformat(), "files": files},
          open(f"{out}/release.json", "w"), indent=2)
EOF
cp "$desktop/THIRD_PARTY_LICENSES.txt" "$out/"
ls -l "$out"
