#!/usr/bin/env python3
"""Writes THIRD_PARTY_LICENSES.txt for everything shipped in the Windows build."""
import json, pathlib, subprocess

desktop = pathlib.Path(__file__).resolve().parent.parent
tauri = desktop / "src-tauri"

tree = subprocess.check_output(
    ["cargo", "tree", "--target", "x86_64-pc-windows-msvc", "-e", "normal", "--prefix", "none", "-f", "{p}"],
    cwd=tauri, text=True)
used = {tuple(l.split()[:2]) for l in tree.splitlines() if l.strip()}
meta = json.loads(subprocess.check_output(["cargo", "metadata", "--format-version", "1"], cwd=tauri, text=True))

packages = []
for p in meta["packages"]:
    if (p["name"], "v" + p["version"]) in used and p["source"]:
        packages.append((p["name"], p["version"], p["license"] or "see files", pathlib.Path(p["manifest_path"]).parent))
for name in ["svelte", "highlight.js", "@tauri-apps/api"]:
    d = desktop / "node_modules" / name
    info = json.loads((d / "package.json").read_text())
    packages.append((name, info["version"], info.get("license", "see files"), d))

texts = {}
lines = ["COPIER includes the following third-party software.", "SQLite (bundled) is in the public domain.", ""]
for name, version, licence, d in sorted(packages):
    lines.append(f"- {name} {version} ({licence})")
    for f in sorted(d.iterdir()):
        if f.is_file() and f.name.upper().startswith(("LICENSE", "LICENCE", "COPYING", "NOTICE")):
            texts.setdefault(f.read_text(errors="replace").strip(), []).append(name)
for text, names in texts.items():
    lines += ["", "=" * 70, "Applies to: " + ", ".join(sorted(set(names))), "=" * 70, text]
(desktop / "THIRD_PARTY_LICENSES.txt").write_text("\n".join(lines) + "\n")
print(f"{len(packages)} packages")
