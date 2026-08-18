#!/usr/bin/env python3
"""Construit le dossier local `icons/` à partir des icônes et tables extraites du jeu.

Les icônes appartiennent à Square Enix : le dossier `icons/` est ignoré par git et
ne doit jamais être commité ni embarqué dans un installateur.

Usage : python -I scripts/build_icons.py <dossier output> <dossier tables> [images] [index]
  <dossier output>  contient index.csv et les PNG extraits
  <dossier tables>  contient weapons.json, armor.json, accessories.json, key_items.json,
                    other_items.json et materia.json
  [images]          dossier des WebP (défaut : ui/public/icons)
  [index]           fichier JSON id -> icône (défaut : ui/src/lib/icons.json)
Sortie : <images>/<nom>.webp (128 px max) et l'index JSON lu par l'interface
"""
import csv
import json
import sys
from pathlib import Path

from PIL import Image

SIZE = 128
KINDS = {
    "weapons": "weapon",
    "armor": "armor",
    "accessories": "accessory",
    "key_items": "keyItem",
    "other_items": "other",
}
# Icônes génériques (catégories, couleurs de matéria) copiées telles quelles.
GENERIC_PREFIXES = (
    "U_Icon_",
    "U_Com_Billboard_ItemCover_",
    "U_MainMenu_MateriaHole",
    "U_MainMenu_MateriaSummon",
    "U_MainMenu_MateriaBase",
    "U_MainMenu_StatusTitleIcon_",
)


def convert(src: Path, dst: Path) -> None:
    with Image.open(src) as im:
        im = im.convert("RGBA")
        im.thumbnail((SIZE, SIZE), Image.LANCZOS)
        im.save(dst, "WEBP", quality=88, method=6)


def main() -> int:
    if len(sys.argv) < 3:
        print(__doc__)
        return 2
    out_dir = Path(sys.argv[1])
    tables = Path(sys.argv[2])
    dest = Path(sys.argv[3]) if len(sys.argv) > 3 else Path("ui/public/icons")
    index_path = Path(sys.argv[4]) if len(sys.argv) > 4 else Path("ui/src/lib/icons.json")
    dest.mkdir(parents=True, exist_ok=True)

    sources: dict[str, Path] = {}
    with open(out_dir / "index.csv", encoding="utf-8-sig", newline="") as f:
        for row in csv.DictReader(f):
            path = out_dir / row["output_file"]
            if path.is_file():
                sources[row["original_name"]] = path

    # Le jeu mélange la casse (Key_ / key_) : repli insensible à la casse.
    lower = {n.lower(): n for n in sources}

    def resolve(ref: str) -> str | None:
        return ref if ref in sources else lower.get(ref.lower())

    used: set[str] = set()
    by_id: dict[str, dict[str, str]] = {}
    missing: list[str] = []

    def load(name: str) -> list[dict]:
        with open(tables / f"{name}.json", encoding="utf-8-sig") as f:
            return json.load(f)["rows"]

    for table, kind in KINDS.items():
        entries: dict[str, str] = {}
        for row in load(table):
            ref = row.get("icon_ref")
            if not ref or ref == "None":
                continue
            found = resolve(ref)
            if found:
                entries[str(row["UniqueID"])] = found
                used.add(found)
            else:
                missing.append(f"{kind} {row['UniqueID']} {ref}")
        by_id[kind] = entries

    # Matières : couleur déduite de la catégorie (voir README des tables).
    materia: dict[str, str] = {}
    for row in load("materia"):
        ref = row.get("icon_ref_derived")
        found = resolve(ref) if ref else None
        if found:
            materia[str(row["UniqueID"])] = found
            used.add(found)
    by_id["materia"] = materia

    generic = sorted(n for n in sources if n.startswith(GENERIC_PREFIXES))
    used.update(generic)

    for name in sorted(used):
        convert(sources[name], dest / f"{name}.webp")

    index = {"size": SIZE, "ext": "webp", "byId": by_id, "generic": generic}
    with open(index_path, "w", encoding="utf-8", newline="\n") as f:
        json.dump(index, f, ensure_ascii=False, indent=1)

    total = sum(p.stat().st_size for p in dest.glob("*.webp"))
    print(f"{len(used)} icônes converties en {SIZE}px WebP, {total / 1e6:.1f} Mo")
    for kind, entries in by_id.items():
        print(f"  {kind}: {len(entries)}")
    print(f"  génériques: {len(generic)}")
    if missing:
        print(f"{len(missing)} sans image :")
        for m in missing:
            print("  ", m)
    return 0


if __name__ == "__main__":
    sys.exit(main())
