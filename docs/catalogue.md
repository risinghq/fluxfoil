# Nuclear data

```bash
fluxfoil targets
```

The tables are in `crates/fluxfoil/data/` and are compiled into the program. An
input file can [add or replace](input.md#nuclides-and-elements) a nuclide or an
element for its own run.

| File | Holds | Written by |
| --- | --- | --- |
| `targets.toml` | the capture reaction of each monitor | hand |
| `thresholds.toml` | the threshold reactions, for the fast flux | hand |
| `elements.toml` | weight, density and absorption of each element | hand |
| `resonances.toml` | the resonances of each target | `tools/resonances.py` |
| `decay.toml` | half-lives and gamma lines | `tools/decay.py` |
| `cascades.toml` | the levels that each product decays through, for coincidence summing | `tools/cascades.py` |
| `fast.toml` | the fission spectrum and each threshold reaction in energy groups | `tools/fast.py` |
| `attenuation.toml` | attenuation of germanium and aluminium | hand |

## Sources

| Value | Source |
| --- | --- |
| Thermal cross sections and resonance integrals | Atlas of Neutron Resonances, as listed by [Pritychenko (2025)](https://arxiv.org/abs/2503.18990) and [Pritychenko and Mughabghab (2012)](https://arxiv.org/abs/1208.2879) |
| Threshold cross sections, median energies and groups | [IRDFF-II](https://www-nds.iaea.org/IRDFF/), averaged over its U-235 thermal fission spectrum, [Trkov et al. (2020)](https://arxiv.org/abs/1909.03336) |
| Resonances | [ENDF/B-VIII.0](https://www.nndc.bnl.gov/endf-b8.0/) |
| Half-lives, gamma energies and intensities, decay schemes | ENSDF, through [IAEA LiveChart](https://www-nds.iaea.org/relnsd/vcharthtml/VChartHTML.html) |
| Attenuation of photons, without coherent scattering | [NIST XCOM](https://physics.nist.gov/PhysRefData/Xcom/html/xcom1.html) |
| Atomic weights | [CIAAW](https://ciaaw.org/atomic-weights.htm) |
| Isotopic abundances | [CIAAW](https://ciaaw.org/isotopic-abundances.htm) |
| Element absorption cross sections | [NIST](https://www.ncnr.nist.gov/resources/n-lengths/list.html) |
| Densities | [NIST](https://physics.nist.gov/PhysRefData/XrayMassCoef/tab1.html) |

The Westcott factor is 1 for every target except Au-197, where it is 1.005.

## Resonances

The effective resonance energy is the weighted mean of $\ln E$ over the
resonances above 0 eV in the evaluated file:

$$\ln \bar E_r = \frac{\sum_i w_i \ln E_i}{\sum_i w_i}, \qquad
w_i = \frac{g_i \Gamma_{n,i} \Gamma_{\gamma,i}}{\Gamma_i E_i^2}$$

Its relative uncertainty is set to 7 %, which covers the largest difference from
the effective energies in use for k0 standardisation.

The table keeps the resonances with 1 % or more of the total weight, because
self-shielding needs only those. The effective energy is computed from all of
them.

## Decay schemes

Each product has the levels of its daughter with the transitions between them.
The decays that feed a level directly are the exits from it less the arrivals from
higher levels, both with their conversion electrons. This makes the levels agree
with the photons that are listed, and needs no beta intensities. For nuclides that
emit positrons, the beta-plus file gives how many of the decays to each level do.

A level that has one exit without an intensity leaves by what arrives. A level
that lives longer than 10 µs starts a new event, so nothing arrives in it. A line
without a place in the scheme gets no correction, such as the 1084 keV line of
Eu-152 and annihilation photons.

## Energy groups

The fission spectrum and the reaction rates in it are divided over 18 groups from
0.1 to 20 MeV. The groups are narrow where the threshold reactions begin. The
table holds shares that add up to 1, so the mean cross section in
`thresholds.toml` alone sets the size of a reaction.

## Gamma lines

The table keeps the lines of the ground state of each product, or of the isomer
for In-115m and Nb-92m, from 60 keV and from 0.1 photons per 100 decays. Weaker lines do not change a peak that holds
them.
