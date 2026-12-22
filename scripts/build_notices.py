#!/usr/bin/env python3
"""Écrit THIRD-PARTY-NOTICES.txt : licences des crates et paquets npm livrés avec l'application.

Usage (depuis la racine du dépôt) : python -I scripts/build_notices.py
Demande cargo et pnpm dans le PATH, et les dépendances de ui/ installées.
"""
import json
import shutil
import subprocess
from pathlib import Path

NAMES = ("LICENSE", "LICENCE", "COPYING", "NOTICE", "OFL", "UNLICENSE")


def run(*args: str) -> str:
    exe = shutil.which(args[0]) or args[0]
    return subprocess.run([exe, *args[1:]], check=True, capture_output=True, encoding="utf-8").stdout


def texts(folder: Path) -> list[str]:
    files = sorted(p for p in folder.iterdir() if p.is_file() and p.name.upper().startswith(NAMES))
    return [p.read_text(encoding="utf-8", errors="replace").strip() for p in files]


def main() -> None:
    found: dict[tuple[str, str], tuple[str, list[str]]] = {}
    meta = json.loads(run("cargo", "metadata", "--format-version", "1",
                          "--filter-platform", "x86_64-pc-windows-msvc"))
    used = {n["id"] for n in meta["resolve"]["nodes"]}
    for p in meta["packages"]:
        if p["id"] in used and p["source"]:
            folder = Path(p["manifest_path"]).parent
            found[(p["name"], p["version"])] = (p["license"] or "see files", texts(folder))
    for license_name, packages in json.loads(run("pnpm", "--dir", "ui", "licenses", "list", "--json")).items():
        for p in packages:
            for version, path in zip(p["versions"], p["paths"]):
                found[(p["name"], version)] = (license_name, texts(Path(path)))

    out = ["Third-party software shipped with or used to build FF7R Save Editor.", ""]
    # Un même texte de licence n'est écrit qu'une fois, avec la liste des paquets concernés.
    by_text: dict[str, list[str]] = {}
    for (name, version), (license_name, licences) in sorted(found.items()):
        out.append(f"{name} {version} ({license_name})")
        for text in licences:
            by_text.setdefault(text, []).append(f"{name} {version}")
    for text, names in by_text.items():
        out += ["", "=" * 78, ", ".join(names), "=" * 78, "", text]
    Path("THIRD-PARTY-NOTICES.txt").write_text("\n".join(out) + "\n", encoding="utf-8", newline="\n")
    missing = [f"{n} {v}" for (n, v), (_, t) in sorted(found.items()) if not t]
    print(f"{len(found)} paquets, {len(missing)} sans fichier de licence : {', '.join(missing)}")


if __name__ == "__main__":
    main()
