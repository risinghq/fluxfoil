# Development

```bash
mise install
mise run check
```

`mise install` pins Rust. `mise run check` runs what CI runs: the formatter,
clippy with and without the `cli` feature, the API docs and the tests.
`cargo run --` stands in for `fluxfoil` in the manual's commands.

- `crates/fluxfoil/`: the library and, in `src/bin/fluxfoil/`, the command.
  - `data/`: the [nuclear data](catalogue.md) the library embeds.
  - `tests/recovery.rs`: makes spectra from a known flux and checks that an
    evaluation finds it again.
- `tools/`: the scripts that write two of the data tables.

## Adding a monitor

1. Add the reaction to `targets.toml` and, when it is new, the element to
   `elements.toml`.
2. Download the target's neutron file from
   [ENDF/B-VIII.0](https://www.nndc.bnl.gov/endf-b8.0/zips/ENDF-B-VIII.0_neutrons.zip)
   and the product's gamma lines from the LiveChart address in
   `tools/decay.py`.
3. Write both tables again. Each script writes the whole table, so its folder
   needs the files of every target.

```bash
python3 -I tools/resonances.py ENDF_DIR > crates/fluxfoil/data/resonances.toml
python3 -I tools/decay.py LIVECHART_DIR > crates/fluxfoil/data/decay.toml
```

A test fails when a target has no element or its product has no decay data.
