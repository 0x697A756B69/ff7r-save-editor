#!/usr/bin/env python3
"""Extrait des tables du jeu les statistiques d'équipement lues par l'écran Équipe.

Usage : python -I scripts/build_gamedata.py <dossier tables> [sortie]
  <dossier tables>  contient equipment_all.json, textmap_US.json et textmap_FR.json
  [sortie]          défaut : ui/src/lib/gear-stats.json

Une entrée par identifiant d'équipement (arme, protection, accessoire) :
  a, ma   attaque physique / magique de l'arme
  d, md   défense physique / magique de la protection
  sd, ss  emplacements de matéria de base : paires liées, emplacements simples
  desc    description {en, fr}
  fx      textes d'effet des accessoires {en: [...], fr: [...]}
Les champs à zéro sont omis.
"""
import json
import sys
from pathlib import Path


def load(path: Path):
    with open(path, encoding="utf-8-sig") as f:
        return json.load(f)


def main() -> int:
    if len(sys.argv) < 2:
        print(__doc__)
        return 2
    tables = Path(sys.argv[1])
    dest = Path(sys.argv[2]) if len(sys.argv) > 2 else Path("ui/src/lib/gear-stats.json")
    text = {"en": load(tables / "textmap_US.json"), "fr": load(tables / "textmap_FR.json")}
    out: dict[str, dict] = {}
    for row in load(tables / "equipment_all.json")["rows"]:
        uid = row.get("UniqueID")
        if not isinstance(uid, int) or uid <= 0:
            continue
        e: dict = {}
        for key, field in (("a", "AttackAdd"), ("ma", "MagicAttackAdd"), ("d", "DefenseAdd"),
                           ("md", "MagicDefenseAdd"), ("sd", "MateriaSlotDouble"), ("ss", "MateriaSlotSingle")):
            v = row.get(field)
            if isinstance(v, int) and v:
                e[key] = v
        detail = row.get("detail") or {}
        desc = {lang: detail.get(code) for lang, code in (("en", "US"), ("fr", "FR")) if detail.get(code)}
        if desc:
            e["desc"] = desc
        keys = [k for k in row.get("EquipmentSkillTextLabel_Array") or [] if isinstance(k, str) and k.startswith("$")]
        fx = {lang: [text[lang][k] for k in keys if k in text[lang]] for lang in text}
        fx = {lang: v for lang, v in fx.items() if v}
        if fx:
            e["fx"] = fx
        if e:
            out[str(uid)] = e
    with open(dest, "w", encoding="utf-8", newline="\n") as f:
        json.dump(out, f, ensure_ascii=False, indent=1, sort_keys=True)
    print(f"{len(out)} équipements écrits dans {dest}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
