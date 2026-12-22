# Data files

Versioned plain-text JSON, derived from the facts in `docs/spec/03-enums-and-ids.md`. No game assets in this folder. Same envelope everywhere (see `schema/entry.schema.json`); names are English only, other languages can be added under `name` later (the UI falls back to `en`). Everything is unconfirmed unless an entry notes "seen in samples".

Files: items, materia, weapons, armor, accessories, characters, chapters (`slot` = LOSD block rank), party_status, item_categories.

## Gaps (absent on purpose, not invented)

- items: consumable ids 23..30 and all Intermission DLC consumables; key items 101, 105..110, 112..114, 125, 128..131, 133..138, 145..147, DLC key items; music tracks 256..303 (no labels). Special item_id values -1 (free inventory slot) and 0 (empty) are not entries.
- weapons: Red XIII has only one weapon; other weapons of Yuffie and Sonon unknown; ids 3423 and 8181 are outside the usual pattern.
- armor: 9005, 9006, 9010, 9011, 9015, 9016, 9041..9049, 9055..9057.
- accessories: 9040, 9050..9054, 9058..9060.
- materia: Intergrade/Intermission additions (Ramuh, Pride and Joy, Yuffie materia); max levels and AP per level (game data, not in the save).
- chapters: names unknown (entries are numbered only); slot mapping is partly contradictory with spec 02 A.1 (chapters 8, 9, 14). Slot ranks 7, 11, 12, 14, 17 unused, 13 unknown.
- party_status 3 and 4: meaning unknown. bgm_id and locations: unknown.
- French names: none provided (not certain of official translations).
