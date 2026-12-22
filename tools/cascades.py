"""Write the decay schemes of the catalogue from IAEA LiveChart CSV files.

    python3 -I tools/cascades.py DIR > crates/fluxfoil/data/cascades.toml

DIR holds the gamma-ray files that tools/decay.py reads. A nuclide that emits
positrons also needs its beta-plus file, such as 58co.bp, from the same address
with rad_types=bp. docs/catalogue.md states how the levels are fed.
"""

import csv
import sys
from collections import defaultdict
from pathlib import Path

# A level that lives longer than this many seconds starts a new event.
LONGEST_COINCIDENCE = 1e-5
# Products whose excited state is the one that is counted.
ISOMERS = {"115in", "92nb"}


def number(text):
    try:
        return float(text)
    except ValueError:
        return None


def rows_of(path):
    isomer = path.stem in ISOMERS
    with path.open() as lines:
        return [r for r in csv.DictReader(lines) if (number(r["p_energy"]) != 0) == isomer]


def level(row, end):
    energy = number(row[f"{end}_level_energy"])
    return None if energy is None else (row["d_symbol"], energy)


def transitions(rows):
    """Those between known levels: start, end, energy, conversion, photons."""
    found = []
    for row in rows:
        start, end, energy = level(row, "start"), level(row, "end"), number(row["energy"])
        if None not in (start, end, energy):
            photons = number(row["intensity"])
            found.append([start, end, energy, number(row["conversion_coeff"]) or 0, photons])
    return found


def with_only_exits(moves):
    """A level with one exit and no intensity for it leaves by what enters it."""
    exits = defaultdict(list)
    for move in moves:
        exits[move[0]].append(move)
    for start in sorted(exits, key=lambda key: -key[1]):
        for move in exits[start]:
            if move[4] is None and len(exits[start]) == 1:
                enters = sum(m[4] * (1 + m[3]) for m in moves if m[1] == start and m[4])
                move[4] = enters / (1 + move[3])
    return [move for move in moves if move[4]]


def scheme(path):
    rows = rows_of(path)
    parent = rows[0]
    mass = int(parent["p_z"]) + int(parent["p_n"])
    name = f'{parent["p_symbol"]}-{mass}{"m" if path.stem in ISOMERS else ""}'
    moves = with_only_exits(transitions(rows))
    lives = {level(r, "start"): number(r["start_level_hl"]) or 0 for r in rows}
    positrons = defaultdict(float)
    if path.with_suffix(".bp").exists():
        for row in rows_of(path.with_suffix(".bp")):
            positrons[row["d_symbol"], number(row["daughter_level_energy"])] += (
                number(row["intensity_beta"]) or 0
            )

    print(f"[{name}]\nlevels = [")
    order = {start: i for i, start in enumerate(sorted({m[0] for m in moves}))}
    for start in order:
        leaves = [m for m in moves if m[0] == start]
        out = sum(m[4] * (1 + m[3]) for m in leaves)
        late = lives.get(start, 0) > LONGEST_COINCIDENCE
        enters = 0 if late else sum(m[4] * (1 + m[3]) for m in moves if m[1] == start)
        fed = max(out - enters, 0)
        extra = f", positrons = {min(positrons[start] / 100, fed / 100):.4g}" if positrons[start] else ""
        print(f"  {{ kev = {start[1]:g}, fed = {fed / 100:.4g}{extra}, gammas = [")
        for _, end, energy, conversion, photons in leaves:
            share = photons * (1 + conversion) / out
            known = end in order and lives.get(end, 0) <= LONGEST_COINCIDENCE
            to = f", to = {order[end]}" if known else ""
            print(f"    {{ kev = {energy}, share = {share:.5g}, conversion = {conversion:.3g}{to} }},")
        print("  ] },")
    print("]\n")


print("# Written by tools/cascades.py from ENSDF through IAEA LiveChart. Do not edit.\n")
for source in sorted(Path(sys.argv[1]).glob("*.csv")):
    scheme(source)
