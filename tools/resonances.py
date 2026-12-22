"""Write the resonance table of the catalogue from ENDF-6 neutron files.

    python3 -I tools/resonances.py DIR > crates/fluxfoil/data/resonances.toml

DIR holds the ENDF/B-VIII.0 files of the targets, such as n-079_Au_197.endf.
docs/catalogue.md states what the table keeps and why.
"""

import math
import re
import sys
from pathlib import Path

KEEP_SHARE = 0.01


def number(field):
    field = field.strip()
    return float(re.sub(r"(?<=[\d.])([+-]\d+)$", r"e\1", field)) if field else 0.0


def records(path):
    """The six numbers of each line in the resolved resonance section."""
    for line in path.read_text().splitlines():
        if line[70:72] == " 2" and line[72:75] == "151":
            yield [number(line[i * 11 : i * 11 + 11]) for i in range(6)]


def breit_wigner(rows, form):
    """Resolved resonances of an LRF 2 or 3 range: target spin, list."""
    spin, orbital_sections = rows[3][0], int(rows[3][4])
    at, found = 4, []
    for _ in range(orbital_sections):
        words, count = int(rows[at][4]), int(rows[at][5])
        for r in rows[at + 1 : at + 1 + count]:
            neutron, gamma = (r[3], r[4]) if form == 2 else (r[2], r[3])
            found.append((r[0], abs(r[1]), abs(neutron), abs(gamma)))
        at += 1 + words // 6
    return spin, found


def r_matrix(rows):
    """The same for an LRF 7 range, whose pair 2 is target plus neutron."""
    spin_groups, at, found = int(rows[3][4]), 4, []
    pair_words = int(rows[at][4])
    spin = abs(rows[at + 3][5])
    at += 1 + pair_words // 6
    for _ in range(spin_groups):
        total_spin, words = abs(rows[at][0]), int(rows[at][4])
        at += 1 + words // 6
        count, lines = int(rows[at][3]), int(rows[at][5])
        step = max(1, lines // count) if count else 1
        for k in range(count):
            r = rows[at + 1 + k * step]
            found.append((r[0], total_spin, sum(map(abs, r[2:6])), abs(r[1])))
        at += 1 + max(lines, 1)
    return spin, found


def table(path):
    rows = list(records(path))
    form = int(rows[2][3])
    spin, found = r_matrix(rows) if form == 7 else breit_wigner(rows, form)
    weighted = []
    for energy, total_spin, neutron, gamma in found:
        if energy <= 0 or neutron + gamma == 0:
            continue
        statistical = (2 * total_spin + 1) / (2 * (2 * spin + 1))
        weight = statistical * neutron * gamma / (neutron + gamma) / energy**2
        weighted.append((weight, energy, statistical, neutron, gamma))
    total = sum(w[0] for w in weighted)
    effective = math.exp(sum(w[0] * math.log(w[1]) for w in weighted) / total)
    print(f'[{path.stem.split("_")[1]}-{int(path.stem.split("_")[2])}]')
    print(f"mass_ratio = {rows[0][1]:.6g}")
    print(f"effective_energy_ev = {effective:.4g}")
    print("resonances = [")
    for weight, energy, statistical, neutron, gamma in sorted(weighted, reverse=True):
        if weight >= KEEP_SHARE * total:
            print(
                f"  {{ energy_ev = {energy:.6g}, spin_factor = {statistical:.6g}, "
                f"neutron_ev = {neutron:.5g}, gamma_ev = {gamma:.5g} }},"
            )
    print("]\n")


print("# Written by tools/resonances.py from ENDF/B-VIII.0. Do not edit.\n")
for endf in sorted(Path(sys.argv[1]).glob("*.endf")):
    table(endf)
