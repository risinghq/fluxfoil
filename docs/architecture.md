# Architecture

[crates/fluxfoil/](../crates/fluxfoil/src/lib.rs) is a library that makes every
decision, and a command behind the default `cli` feature that reads files and
prints. The library does no file access, so the [site](#site) runs it in the
browser. The steps below follow `fluxfoil run`.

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

## Site

[apps/site/](../apps/site/src/app.tsx) is one page with no server: the files
that a person chooses never leave the browser.

1. [files.ts](../apps/site/src/files.ts) finds the input file among the chosen
   ones and matches the others to the spectra it names.
2. [crates/fluxfoil-wasm/](../crates/fluxfoil-wasm/src/lib.rs) takes the text of
   the input and of each spectrum, and returns the `Evaluation` as the JSON that
   `--json` prints. [evaluation.ts](../apps/site/src/evaluation.ts) is the type
   of that JSON and changes with it.
3. [results.tsx](../apps/site/src/results.tsx) shows it. It rounds and draws,
   and computes nothing: the counts around a peak and the sampled efficiency
   curve come from the library.

The page opens on the synthetic irradiation. The build evaluates it with the
command, so [example.ts](../apps/site/src/example.ts) has the result before the
wasm loads. Its spectra load only when an evaluation needs them.
