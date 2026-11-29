#!/usr/bin/env python3
"""Scale a map sketch (data/map_sketches/<name>.toml) to a larger map (prompt 143).

Every coordinate (`position_m`, `points_m`, `polygon_m`, `center_m`) and radius
(`radius_m`) is multiplied by `--factor`, the map's `size_m` is set to `--size`,
and the building count of every `[[village]]` grows with the area (factor
squared), so the density stays that of the original. Widths of roads, rivers and
rails, spacings, gaps, field sizes and heights stay as they are: the city has the
same streets and houses, only more of them. Start entries are dropped (a larger
map takes its own starts; add them by hand). Prints the new sketch to stdout.

    python3 -I tools/scale_sketch.py data/map_sketches/river_city.toml \
        --factor 1.6667 --size 6000 4000 --name test_huge_city > out.toml
"""

import argparse
import re
import sys

COORDS = ("position_m", "points_m", "polygon_m", "center_m")
NUMBER = re.compile(r"-?\d+(?:\.\d+)?")


def scale_numbers(text: str, factor: float) -> str:
    return NUMBER.sub(lambda m: str(round(float(m.group(0)) * factor)), text)


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("sketch")
    parser.add_argument("--factor", type=float, required=True)
    parser.add_argument("--size", type=int, nargs=2, required=True)
    parser.add_argument("--name", required=True)
    args = parser.parse_args()

    out = []
    table = ""
    skip = False
    with open(args.sketch, encoding="utf-8") as f:
        lines = f.read().splitlines()
    for line in lines:
        stripped = line.strip()
        if stripped.startswith("[["):
            table = stripped
            skip = table == "[[start]]"
        elif stripped.startswith("[") and not stripped.startswith("[["):
            table = stripped
            skip = False
        if skip:
            continue
        key = stripped.split("=", 1)[0].strip() if "=" in stripped else ""
        if not table and key == "name":
            line = f'name = "{args.name}"'
        elif not table and key == "size_m":
            line = f"size_m = [{args.size[0]}, {args.size[1]}]"
        elif key in COORDS:
            head, rest = line.split("=", 1)
            line = f"{head}={scale_numbers(rest, args.factor)}"
        elif key == "radius_m":
            head, rest = line.split("=", 1)
            line = f"{head}={scale_numbers(rest, args.factor)}"
        elif key == "count" and table == "[[village]]":
            head, rest = line.split("=", 1)
            line = f"{head}={scale_numbers(rest, args.factor * args.factor)}"
        out.append(line)
    # Drop the blank lines the removed start tables leave behind.
    text = re.sub(r"\n{3,}", "\n\n", "\n".join(out)) + "\n"
    sys.stdout.write(text)
    return 0


if __name__ == "__main__":
    sys.exit(main())
