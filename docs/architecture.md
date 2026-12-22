# Architecture

fluxfoil is one crate, [crates/fluxfoil/](../crates/fluxfoil/src/lib.rs): a
library that makes every decision, and a command behind the default `cli`
feature that reads files and prints. The library does no file access. This page
follows `fluxfoil run`.

1. [run.rs](../crates/fluxfoil/src/bin/fluxfoil/run.rs) reads the input file and
   gives the library a function that loads a spectrum by name.
2. [irradiation.rs](../crates/fluxfoil/src/irradiation.rs) turns the text into
   an `Irradiation` and checks each value on its own.
3. [evaluate.rs](../crates/fluxfoil/src/evaluate.rs) runs the steps below and
   collects the `Evaluation`, the one value that the command prints as text or
   JSON.
4. [spectrum.rs](../crates/fluxfoil/src/spectrum.rs) holds the counts and the
   energy scale. [peak.rs](../crates/fluxfoil/src/peak.rs) finds and sums the
   peaks.
5. [activity.rs](../crates/fluxfoil/src/activity.rs) turns peaks into a
   `Reading` per line. The calibration source and the monitors both go through
   it.
6. [efficiency.rs](../crates/fluxfoil/src/efficiency.rs) fits the readings of
   the source to a `Curve`, which turns the readings of a monitor into an
   activity.
7. [sample.rs](../crates/fluxfoil/src/sample.rs) counts the target atoms of a
   monitor and takes its two factors from
   [shielding.rs](../crates/fluxfoil/src/shielding.rs).
8. [flux.rs](../crates/fluxfoil/src/flux.rs) receives one `Probe` per monitor,
   its rate and factors, and solves for the flux.

Three modules serve all the steps:

- [uncertain.rs](../crates/fluxfoil/src/uncertain.rs): `Measured` is a value as
  the input or a table writes it. `Uncertain` is a value with a named
  contribution from each source, and `propagate` carries those through a
  function.
- [catalogue.rs](../crates/fluxfoil/src/catalogue.rs): the
  [nuclear data](catalogue.md).
- [linear.rs](../crates/fluxfoil/src/linear.rs): the least-squares solution as
  a matrix that acts on the data, so uncertainties pass through it too.
