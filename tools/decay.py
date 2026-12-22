"""Write the decay table of the catalogue from IAEA LiveChart CSV files.

    python3 -I tools/decay.py DIR > crates/fluxfoil/data/decay.toml

DIR holds one gamma-ray CSV per product, such as 198au.csv, downloaded from
https://www-nds.iaea.org/relnsd/v1/data?fields=decay_rads&nuclides=198au&rad_types=g
docs/catalogue.md states which lines the table keeps.
"""

import csv
import sys
from pathlib import Path

LOWEST_ENERGY_KEV = 60
LOWEST_INTENSITY = 0.1
# Products whose excited state is the one that is counted.
ISOMERS = {"115in", "92nb"}


def number(text):
    try:
        return float(text)
    except ValueError:
        return None


def table(path):
    isomer = path.stem in ISOMERS
    with path.open() as lines:
        rows = [r for r in csv.DictReader(lines) if (number(r["p_energy"]) != 0) == isomer]
    parent = rows[0]
    mass = int(parent["p_z"]) + int(parent["p_n"])
    print(f'[{parent["p_symbol"]}-{mass}{"m" if isomer else ""}]')
    seconds, sigma = float(parent["half_life_sec"]), float(parent["unc_hls"])
    print(f"half_life_s = [{seconds:.10g}, {sigma:.4g}]")
    print("lines = [")
    for row in sorted(rows, key=lambda r: number(r["energy"]) or 0):
        energy, intensity = number(row["energy"]), number(row["intensity"])
        if None in (energy, intensity):
            continue
        if energy >= LOWEST_ENERGY_KEV and intensity >= LOWEST_INTENSITY:
            sigma = number(row["unc_i"]) or 0
            print(f"  {{ energy_kev = {energy}, percent = [{intensity:.6g}, {sigma:.3g}] }},")
    print("]\n")


print("# Written by tools/decay.py from ENSDF through IAEA LiveChart. Do not edit.\n")
for source in sorted(Path(sys.argv[1]).glob("*.csv")):
    table(source)
