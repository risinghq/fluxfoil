# Architecture

[crates/fluxfoil/](../crates/fluxfoil/src/lib.rs) is a library that makes every
decision, and a command behind the default `cli` feature that reads files and
prints. The library does no file access, so the [site](#site) runs it in the
browser. The steps below follow `fluxfoil run`.

1. [run.rs](../crates/fluxfoil/src/bin/fluxfoil/run.rs) reads the input file and
   gives the library a function that loads the bytes of a file by name.
2. [irradiation.rs](../crates/fluxfoil/src/irradiation.rs) turns the text into
   an `Irradiation` and checks each value on its own.
3. [evaluate.rs](../crates/fluxfoil/src/evaluate.rs) runs the steps below and
   collects the `Evaluation`, the one value that the command prints as text or
   JSON.
4. [file/](../crates/fluxfoil/src/file/mod.rs) turns those bytes into a
   `CountFile`, with a module for each [format](formats.md). It holds a spectrum or
   the peak areas that another program found.
5. [spectrum.rs](../crates/fluxfoil/src/spectrum.rs) holds the counts and the
   energy scale. [peak.rs](../crates/fluxfoil/src/peak.rs) finds and sums the
   peaks.
6. [activity.rs](../crates/fluxfoil/src/activity.rs) turns peaks into a
   `Reading` per line. The calibration source and the monitors both go through
   it.
7. [efficiency.rs](../crates/fluxfoil/src/efficiency.rs) fits the readings of
   the source to a `Curve`, which turns the readings of a monitor into an
   activity. With the size of the crystal,
   [coincidence.rs](../crates/fluxfoil/src/coincidence.rs) first gives each line
   the share of its counts that summing leaves, from the total efficiency of
   [crystal.rs](../crates/fluxfoil/src/crystal.rs). It needs the curve too, so
   `evaluate.rs` repeats both until they settle.
8. [sample.rs](../crates/fluxfoil/src/sample.rs) counts the target atoms of a
   monitor and takes its two factors from
   [shielding.rs](../crates/fluxfoil/src/shielding.rs).
9. [flux.rs](../crates/fluxfoil/src/flux.rs) receives one `Probe` per capture
   monitor, its rate and factors, and solves for the flux. The
   threshold monitors go to [fast.rs](../crates/fluxfoil/src/fast.rs), which
   adjusts the fission spectrum to them.

Three modules serve all the steps:

- [uncertain.rs](../crates/fluxfoil/src/uncertain.rs): `Measured` is a value as
  the input or a table writes it. `Uncertain` is a value with a named
  contribution from each source, and `propagate` carries those through a
  function.
- [catalogue.rs](../crates/fluxfoil/src/catalogue.rs): the
  [nuclear data](catalogue.md). Each evaluation builds its own `Catalogue`, the
  tables of the input over the built-in ones.
- [linear.rs](../crates/fluxfoil/src/linear.rs): the least-squares solution as
  a matrix that acts on the data, so uncertainties pass through it too.

## Site

[apps/site/](../apps/site/src/router.ts) has no server: the files that a person
chooses never leave the browser. An introduction leads to two groups of pages,
four steps that ask for a measurement and three pages that show a result.

1. [measurement.ts](../apps/site/src/measurement.ts) is what the four steps fill
   in, as the text of each field. It writes that as the [input file](input.md)
   and reads one back, so the site and the command open the same setups. A date
   with an offset is read back in UTC.
2. [problems.ts](../apps/site/src/problems.ts) lists what is missing or wrong in
   a field. A step shows its problems once the person tries to leave it. What
   only the evaluation can tell comes from the library.
3. [crates/fluxfoil-wasm/](../crates/fluxfoil-wasm/src/lib.rs) takes the text of
   the input and the bytes of each file, and returns the `Evaluation` as the JSON that
   `--json` prints. [evaluation.ts](../apps/site/src/evaluation.ts) is the type
   of that JSON and changes with it.
4. The [pages](../apps/site/src/pages/flux.tsx) of the result round and draw,
   and compute nothing: the counts around a peak and the sampled efficiency
   curve come from the library.

[session.ts](../apps/site/src/session.ts) holds what the pages share: the
measurement, its files and the result. It keeps them in the browser's local
storage, under a prefix whose number goes up when their shape changes.

The result pages show the synthetic irradiation until a person evaluates their
own. The build evaluates it with the command, so
[example.ts](../apps/site/src/example.ts) has the result before the wasm loads.
Its spectra load only when someone fills in the example.
