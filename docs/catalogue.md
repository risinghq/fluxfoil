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

## Sources

| Value | Source |
| --- | --- |
| Thermal cross sections and resonance integrals | Atlas of Neutron Resonances, as listed by [Pritychenko (2025)](https://arxiv.org/abs/2503.18990) and [Pritychenko and Mughabghab (2012)](https://arxiv.org/abs/1208.2879) |
| Threshold cross sections and median energies | [IRDFF-II](https://www-nds.iaea.org/IRDFF/), averaged over its U-235 thermal fission spectrum, [Trkov et al. (2020)](https://arxiv.org/abs/1909.03336) |
| Resonances | [ENDF/B-VIII.0](https://www.nndc.bnl.gov/endf-b8.0/) |
| Half-lives, gamma energies and intensities | ENSDF, through [IAEA LiveChart](https://www-nds.iaea.org/relnsd/vcharthtml/VChartHTML.html) |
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

## Gamma lines

The table keeps the lines of the ground state of each product, or of the isomer
for In-115m and Nb-92m, from 60 keV and from 0.1 photons per 100 decays. Weaker lines do not change a peak that holds
them.
