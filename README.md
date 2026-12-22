# fluxfoil

fluxfoil measures the neutron flux of an irradiation position from activated
monitors, such as gold, manganese and scandium. It reads the gamma spectra of
the monitors and of an Eu-152 source, and gives the thermal flux, the
epithermal flux and the shape parameter alpha, each with its uncertainty and
the causes of it. It covers monitors made by neutron capture. Threshold
reactions and the fast flux are outside it.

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
- Peaks are found and summed from the spectrum, with nearby lines of the same
  nuclide counted together. Any region can be set by hand.
- The efficiency curve comes from the calibration source, with the
  uncertainty of its certificate kept common to every monitor.
- Foils, wires and spheres are corrected for thermal and resonance
  self-shielding.
- Two monitors give both fluxes, and three or more can fit alpha too.
- Every result lists the inputs that contribute most to its uncertainty.
- `--json` gives every number, including the counts and region of each peak.
- The cross sections, resonances and decay data are built in, each from a
  named source. The input can add nuclides and elements or replace them.

## Links

- [Manual](docs/readme.md)
- [Input file](docs/input.md)
- [Theory](docs/theory.md)
