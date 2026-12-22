"""Write the fast-neutron table of the catalogue from IRDFF-II.

    python3 -I tools/fast.py IRDFF-II.g640 IRDFF-II_sp.g > crates/fluxfoil/data/fast.toml

The first file holds the group cross sections and the second the reference
spectra, both from https://www-nds.iaea.org/IRDFF/.
docs/catalogue.md states what the table keeps.
"""

import re
import sys
from bisect import bisect_right

EDGES_MEV = [
    0.1, 0.2, 0.3, 0.45, 0.7, 1.0, 1.4, 2.0, 2.5, 3.0,
    3.7, 4.5, 5.5, 6.7, 8.2, 10.0, 12.0, 14.0, 20.0,
]  # fmt: skip
STEP_EV = 1e4
# Material, file and section of each reaction.
REACTIONS = {
    "Al-27(n,p)": (1325, 3, 103),
    "Al-27(n,a)": (1325, 3, 107),
    "Ti-46(n,p)": (2225, 3, 103),
    "Ti-47(n,p)": (2228, 3, 103),
    "Ti-48(n,p)": (2231, 3, 103),
    "Fe-54(n,p)": (2625, 3, 103),
    "Fe-56(n,p)": (2631, 3, 103),
    "Ni-58(n,p)": (2825, 3, 103),
    "Nb-93(n,2n)": (4125, 10, 16),
    "In-115(n,n')": (4931, 10, 4),
}
URANIUM_FISSION = (9228, 3, 261)


def number(field):
    field = field.strip()
    return float(re.sub(r"(?<=[\d.])([+-]\d+)$", r"e\1", field)) if field else 0.0


def histogram(path, section):
    """Energies in eV, and the value from each one to the next."""
    lines = []
    with open(path, encoding="latin-1") as file:
        for line in file:
            try:
                key = int(line[66:70]), int(line[70:72]), int(line[72:75])
            except ValueError:
                continue
            if key == section:
                lines.append([number(line[i * 11 : i * 11 + 11]) for i in range(6)])
    ranges, points = int(lines[1][4]), int(lines[1][5])
    words = [w for line in lines[2 + (ranges + 2) // 3 :] for w in line][: 2 * points]
    return words[::2], words[1::2]


def value(table, energy):
    at = bisect_right(table[0], energy) - 1
    return table[1][at] if 0 <= at < len(table[0]) - 1 else 0.0


def grouped(density):
    """The integral of a density over each group."""
    found = []
    for low, high in zip(EDGES_MEV, EDGES_MEV[1:]):
        steps = round((high - low) * 1e6 / STEP_EV)
        centres = (low * 1e6 + (i + 0.5) * STEP_EV for i in range(steps))
        found.append(sum(density(energy) for energy in centres) * STEP_EV)
    return found


def listed(values):
    return "[" + ", ".join(f"{v:.4g}" for v in values) + "]"


sections, spectra = sys.argv[1:]
fission = histogram(spectra, URANIUM_FISSION)
total = sum(
    y * (high - low) for low, high, y in zip(fission[0], fission[0][1:], fission[1])
)
print("# Written by tools/fast.py from IRDFF-II. Do not edit.\n")
print("# Edges of the groups, and the fraction of the fission neutrons in each.")
print(f"edges_mev = {listed(EDGES_MEV)}")
print(f"fission = {listed(v / total for v in grouped(lambda e: value(fission, e)))}\n")
print("# How the reactions in the fission spectrum divide over the groups.")
print("[shares]")
for name, section in REACTIONS.items():
    table = histogram(sections, section)
    rates = grouped(lambda e: value(fission, e) * value(table, e))
    print(f'"{name}" = {listed(rate / sum(rates) for rate in rates)}')
