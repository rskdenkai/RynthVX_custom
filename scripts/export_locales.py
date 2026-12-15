#!/usr/bin/env python3
"""Split assets/locales/catalogue.json into per-language JSON files."""

import json
from pathlib import Path


def main() -> None:
    locales_dir = Path(__file__).resolve().parent.parent / "assets" / "locales"
    catalogue_path = locales_dir / "catalogue.json"
    with catalogue_path.open("r", encoding="utf-8") as f:
        catalogue = json.load(f)

    locales = catalogue.get("locales", {})
    for lang, translations in sorted(locales.items()):
        out_path = locales_dir / f"{lang}.json"
        ordered = dict(sorted(translations.items()))
        with out_path.open("w", encoding="utf-8", newline="\n") as f:
            json.dump(ordered, f, ensure_ascii=False, indent=2)
            f.write("\n")
        print(f"Exported {len(ordered)} entries -> {out_path.name}")


if __name__ == "__main__":
    main()
