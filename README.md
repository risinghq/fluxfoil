# fluxfoil

fluxfoil measures the neutron flux of an irradiation position from activated
monitors, such as gold, manganese and scandium. It reads the gamma spectra of
the monitors and of an Eu-152 source, or the peak areas from another program, and
gives the thermal flux, the epithermal flux and the shape parameter alpha, each
with its uncertainty and the causes of it. Threshold monitors, such as indium
and nickel, give the flux and the spectrum of the fast neutrons.

## Install

```bash
cargo install --git https://github.com/risinghq/fluxfoil
```

## Example

```bash
fluxfoil new    # writes irradiation.toml, to fill in
fluxfoil run    # reads it and prints the fluxes
```

The [synthetic irradiation](crates/fluxfoil/examples/synthetic/irradiation.toml)
is a complete input with its spectra, computed from a known flux.

The same evaluation runs in the browser at
[fluxfoil.rising.sh](https://fluxfoil.rising.sh), with a figure of every peak.
The files stay on your computer.

## Features

- One text file describes the irradiation, the detector and the monitors.
- Spectra come from Genie CNF, IAEA SPE or TKA files, and peak areas from Genie
  reports, text tables or Excel workbooks.
- Peaks are found and summed from the spectrum, with nearby lines of the same
  nuclide counted together. Any region can be set by hand.
- The efficiency curve comes from the calibration source, with the
  uncertainty of its certificate kept common to every monitor.
- Foils, wires and spheres are corrected for thermal and resonance
  self-shielding.
- Coincidence summing is calculated from the decay schemes and the size of the
  crystal.
- Monitors can be irradiated bare or under cadmium.
- Two monitors give both fluxes, and three or more can fit alpha too.
- Every result lists the inputs that contribute most to its uncertainty.
- `--json` gives every number, including the counts and region of each peak.
- The cross sections, resonances and decay data are built in, each from a
  named source. The input can add captures, threshold reactions and
  elements or replace them.

## Links

- [Manual](docs/readme.md)
- [Input file](docs/input.md)
- [Theory](docs/theory.md)
