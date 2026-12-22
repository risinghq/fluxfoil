# Input file

```bash
fluxfoil new [FILE]
fluxfoil run [FILE] [--json]
fluxfoil targets
```

`new` writes an example to fill in and refuses to replace a file. `run`
evaluates the file and prints the results. `targets` lists the monitors the
catalogue knows. FILE is `irradiation.toml` when it is left out. Results go to
the standard output, warnings and errors to the standard error.

The file is [TOML](https://toml.io). An unknown key is an error.

- A value with its standard uncertainty is written `[value, uncertainty]`. A
  plain number has no uncertainty.
- A date is written `2026-01-15T12:00:00`. Without a time it is midnight. Give
  every date a UTC offset, as in `2026-01-15T12:00:00-05:00`, or none of them.
- Spectra are TKA files, named relative to the folder of the input file. A TKA
  file has one number per line: the live time and the real time in seconds, and
  then the counts of channel 3 onwards.

## Irradiation

`name` at the top of the file is the title of the results.

| Key in `[irradiation]` | Meaning |
| --- | --- |
| `end` | when the irradiation ended |
| `seconds` | how long it lasted, at constant flux |

## Flux

The whole table is optional.

| Key in `[flux]` | Meaning |
| --- | --- |
| `alpha` | shape parameter of the epithermal flux; fitted when left out |
| `neutron_temperature_k` | temperature of the thermal neutrons, 293.59 by default; used for self-shielding |

## Detector

`energy_points` in `[detector]` lists pairs of an energy in keV and its
channel, read off a spectrum. Two pairs give a straight scale, and three or more
a parabola. A peak must lie within 2 keV of where the scale puts it.

| Key in `[detector.efficiency]` | Meaning |
| --- | --- |
| `source` | `{ nuclide = "Eu-152", activity_bq = [35000, 900], date = 2020-01-01 }`, from the certificate |
| `spectrum` | the spectrum of the source |
| `started` | when its count began |
| `live`, `real` | counting times in seconds, to replace those in the spectrum |
| `lines` | the lines to use; by default those with 2 % intensity or more |
| `degree` | degree of the efficiency curve, 3 by default when there are enough lines |

Count the source at the same place in front of the detector as the monitors.

## Monitors

Each monitor is a `[[monitor]]` table.

| Key | Meaning |
| --- | --- |
| `name` | the name in the results |
| `target` | the capturing nuclide, one of `fluxfoil targets` or of the [file itself](#nuclides-and-elements) |
| `spectrum`, `started`, `live`, `real` | as for the calibration source |
| `lines` | the lines to use; by default those of `fluxfoil targets` |
| `mass_mg` | mass of the whole monitor, alloy included |
| `composition` | mass fraction of each element, adding up to 1; the pure element when left out |
| `density` | in g/cm³; estimated from the elements when left out |
| `shape` | `"foil"`, `"wire"` or `"sphere"` |
| `thickness_mm` | of a foil |
| `diameter_mm` | of a wire or sphere, or of a round foil whose thickness should come from its mass |
| `shielding` | known factors, instead of a shape: `{ thermal = [0.99, 0.01], resonance = [0.85, 0.03] }` |

A monitor without a `shape` or `shielding` gets no self-shielding correction,
and `run` warns about it. A short cylinder is none of the three shapes, so its
factors go in `shielding`.

## Lines

A line is an energy in keV, or a table with that energy and what to change:

```toml
lines = [889.3, { kev = 1120.5, region = [2232, 2247], correction = [1.02, 0.01] }]
```

- `region` is the channels to sum, when the automatic region is not the right
  one. Both ends belong to it. Four channels on each side give the continuum.
  The results print the region of every peak.
- `correction` multiplies the net area of the peak. It is for an effect that is
  not in the calculation, such as coincidence summing, absorption in the sample
  or a count at another distance.

## Nuclides and elements

A `[target.NAME]` table gives the data of a nuclide that the
[catalogue](catalogue.md) lacks, and a monitor then names it as its `target`.
With the name of a listed nuclide, the table replaces it.

| Key | Meaning |
| --- | --- |
| `element` | symbol of its element |
| `abundance` | fraction of the element's atoms, 1 at most |
| `thermal` | capture cross section at 2200 m/s, in barn |
| `integral` | resonance integral above 0.55 eV with its 1/v part, in barn |
| `effective_energy_ev` | effective resonance energy |
| `westcott` | Westcott factor, 1 when left out |
| `product` | name of the nuclide it becomes |
| `half_life_s` | half-life of the product in seconds |
| `lines` | gamma lines of the product, as `{ energy_kev = 739.5, percent = [12.12, 0.15] }` with the photons per 100 decays |
| `resonances` | `{ energy_ev, spin_factor, neutron_ev, gamma_ev }` for each resonance: its energy, statistical factor, neutron width and capture width |

Only a monitor with a `shape` needs `resonances`.

An `[element.SYMBOL]` table does the same for an element.

| Key | Meaning |
| --- | --- |
| `weight` | atomic weight |
| `density` | in g/cm³ |
| `absorption` | absorption cross section at 2200 m/s, in barn |

## Results

`run` prints the two fluxes, their ratio and alpha, and then the inputs behind
the uncertainty of each flux with their share of the variance. Below them are the
peaks, the activity, the reaction rate and the self-shielding factors of each
monitor, and the points of the efficiency curve. With more monitors than
unknowns, each monitor also shows its distance from the fit in standard
uncertainties. Uncertainties are one standard uncertainty.

`--json` prints the same results with all their digits, and adds what a figure
needs: the counts and the continuum around each peak, and the efficiency curve
at a series of energies.
