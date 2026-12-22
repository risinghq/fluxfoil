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
- Spectra and peak tables are named relative to the folder of the input file.

## Spectra and peak tables

Each count is one file. Its content tells its format, whatever its name is.

| Format | Brings | Lacks |
| --- | --- | --- |
| Genie CNF | counts, times, start, energy scale | |
| IAEA SPE | counts, and the times, start and energy scale when it has their blocks | |
| TKA, one number per line: live time, real time, then the counts of channel 3 onwards | counts and times | start, energy scale |
| Genie peak report, saved as text | peak areas, times, start | |
| Table, as text or an Excel workbook | peak areas, and the times when it has them | start |

What a file lacks goes in the input. What the input states replaces what the
file says. CNF, SPE and Genie reports hold the local time of the computer, so
the other dates need that same clock and no UTC offset.

A table has one row for each peak, with its energy in keV, its net area and one
standard uncertainty of that area:

```text
Live time (s); 3600
Real time (s); 3650
Energy (keV); Net area; Uncertainty
411.8; 12345; 120
```

- The columns can be separated by tabs, semicolons, commas or spaces, and stand
  in any order when they have titles, in English or Spanish. Without titles they
  are the three above.
- An uncertainty whose title has a `%` is a share of the area.
- The decimal mark can be a point or a comma.
- A workbook is read from the first sheet that holds such a table.
- Each area belongs to one line. Leave out a peak that also holds the line of
  another nuclide. Lines of one nuclide within 2 keV of the same row count as
  summed in it. Leave out a row that sums lines farther apart.

A Genie report can write the day or the month first. Its start is read when one
of its dates allows only one of the two orders. Its uncertainties are divided by
the number of sigmas it was printed with.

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

| Key in `[detector]` | Meaning |
| --- | --- |
| `energy_points` | pairs of an energy in keV and its channel, as in `[[121.78, 244], [1408.01, 2821]]`; the scale of each file when left out |
| `continuum_channels` | channels on each side of a peak that give its continuum, 4 by default; `[4, 8]` for the left and the right |

Two `energy_points` give a straight scale, and three or more a parabola. A peak
must lie within 2 keV of where the scale puts it.

With the size of the crystal, the counts that
[coincidence summing](theory.md#coincidence-summing) takes from each peak are
calculated and put back. The table is optional.

| Key in `[detector.crystal]` | Meaning |
| --- | --- |
| `diameter_mm`, `length_mm` | of the germanium, from the data sheet of the detector |
| `distance_mm` | from the source to the germanium: the distance to the end cap and the gap behind it, often 5 mm |
| `dead_layer_mm` | germanium at the front that does not count, 0.7 by default; near 0 for an n-type crystal |
| `window_mm` | aluminium in front of the crystal, 1 by default |

| Key in `[detector.efficiency]` | Meaning |
| --- | --- |
| `source` | `{ nuclide = "Eu-152", activity_bq = [35000, 900], date = 2020-01-01 }`, from the certificate |
| `spectrum` | the [file](#spectra-and-peak-tables) of the source |
| `started` | when its count began, unless the file says it |
| `live`, `real` | counting times in seconds, unless the file says them |
| `lines` | the lines to use; by default those with 2 % intensity or more |
| `degree` | degree of the efficiency curve, 3 by default when there are enough lines |

Count the source at the same place in front of the detector as the monitors.

## Monitors

Each monitor is a `[[monitor]]` table.

| Key | Meaning |
| --- | --- |
| `name` | the name in the results |
| `target` | what reacts: a capturing nuclide such as `"Au-197"`, or a threshold reaction such as `"Ni-58(n,p)"`; one of `fluxfoil targets` or of the [file itself](#nuclides-and-elements) |
| `spectrum`, `started`, `live`, `real` | as for the calibration source |
| `lines` | the lines to use; by default those of `fluxfoil targets` |
| `mass_mg` | mass of the whole monitor, alloy included |
| `composition` | mass fraction of each element, adding up to 1; the pure element when left out |
| `density` | in g/cm³; estimated from the elements when left out |
| `shape` | `"foil"`, `"wire"` or `"sphere"` |
| `thickness_mm` | of a foil |
| `diameter_mm` | of a wire or sphere, or of a round foil whose thickness should come from its mass |
| `shielding` | known factors, instead of a shape: `{ thermal = [0.99, 0.01], resonance = [0.85, 0.03] }` |
| `cadmium` | for a monitor irradiated under cadmium, its [transmission factor](theory.md#cadmium-covers), as in `[0.991, 0.005]` |

A monitor without a `shape` or `shielding` gets no self-shielding correction,
and `run` warns about it. A short cylinder is none of the three shapes, so its
factors go in `shielding`.

A threshold reaction gives the [fast flux](theory.md#fast-flux). It takes no
`shape`, `shielding` or `cadmium`, and does not count among the monitors that the
thermal and epithermal fluxes need.

## Lines

A line is an energy in keV, or a table with that energy and what to change:

```toml
lines = [889.3, { kev = 1120.5, region = [2232, 2247], correction = [1.02, 0.01] }]
```

- `region` is the channels to sum, when the automatic region is not the right
  one. Both ends belong to it. The results print the region of every peak.
- `continuum` replaces `continuum_channels` of the detector for this line.
- `correction` multiplies the net area of the peak. It is for an effect that is
  not in the calculation, such as absorption in the sample or a count at another
  distance. Do not use it for coincidence summing together with
  `[detector.crystal]`, which corrects for that already.

A file of peak areas has no channels, so its lines take only a `correction`. Its
usual lines are those the table lists.

## Nuclides and elements

A `[target.NAME]` table gives the data of a reaction that the
[catalogue](catalogue.md) lacks, and a monitor then names it as its `target`.
With the name of a listed one, the table replaces it. A name with brackets needs
quotes, as in `[target."Zn-64(n,p)"]`.

| Key | Meaning |
| --- | --- |
| `element` | symbol of its element |
| `abundance` | fraction of the element's atoms, 1 at most |
| `product` | name of the nuclide it becomes |
| `half_life_s` | half-life of the product in seconds |
| `lines` | gamma lines of the product, as `{ energy_kev = 739.5, percent = [12.12, 0.15] }` with the photons per 100 decays |

A capture also has these keys:

| Key | Meaning |
| --- | --- |
| `thermal` | capture cross section at 2200 m/s, in barn |
| `integral` | resonance integral above 0.55 eV with its 1/v part, in barn |
| `effective_energy_ev` | effective resonance energy |
| `westcott` | Westcott factor, 1 when left out |
| `resonances` | `{ energy_ev, spin_factor, neutron_ev, gamma_ev }` for each resonance: its energy, statistical factor, neutron width and capture width; only for a monitor with a `shape` |

A threshold reaction has these instead:

| Key | Meaning |
| --- | --- |
| `average_mb` | mean cross section in the fission spectrum of U-235, in millibarn |
| `cross_section_mb` | cross section at two energies or more, as `[[2.0, 43], [3.0, 191]]` in MeV and millibarn, from the lowest energy; straight between them and zero outside |
| `median_mev` | energy above which half of the reactions happen; calculated when `cross_section_mb` is there |

Only the shape of `cross_section_mb` counts, because `average_mb` sets its size.
Without it, the monitor gives its own fast flux and takes no part in the
[spectrum](theory.md#fast-flux).

A product that the catalogue does not list has no decay scheme, so its lines get
no correction for coincidence summing.

An `[element.SYMBOL]` table does the same for an element.

| Key | Meaning |
| --- | --- |
| `weight` | atomic weight |
| `density` | in g/cm³ |
| `absorption` | absorption cross section at 2200 m/s, in barn |

## Results

`run` prints the two fluxes, their ratio and alpha. With threshold monitors it
adds the fast flux above 1 MeV, its spectrum in groups, and what each monitor
gives alone with its median energy. Then come the inputs behind
the uncertainty of each flux with their share of the variance. Below them are the
peaks with the share that summing leaves in them, the activity, the reaction rate and the self-shielding factors of each
monitor, and the points of the efficiency curve. With more monitors than
unknowns, each monitor also shows its distance from the fit in standard
uncertainties. Uncertainties are one standard uncertainty.

`--json` prints the same results with all their digits, and adds what a figure
needs: the counts and the continuum around each peak, and the efficiency curve
at a series of energies.
