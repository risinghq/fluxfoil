# Development

```bash
mise install
mise run check
```

`mise install` installs Rust, bun and wasm-bindgen at their pinned versions.
`mise run check` checks the crates: the formatter, clippy with and without the
`cli` feature, the API docs and the tests. `cargo run --` stands in for
`fluxfoil` in the manual's commands.

- `crates/fluxfoil/`: the library and, in `src/bin/fluxfoil/`, the command.
  - `data/`: the [nuclear data](catalogue.md) the library embeds.
  - `examples/synthetic/`: an irradiation whose spectra are computed from a
    known flux. `mise run example` writes them again.
  - `tests/recovery.rs`: computes spectra in the same way and checks that an
    evaluation finds the flux again.
- `crates/fluxfoil-wasm/`: the library for a browser.
- `apps/site/`: the site that uses it.
- `tools/`: the scripts that write two of the data tables.

## Site

```bash
mise run site-dev    # serves it with live reload
mise run site        # type-checks it and builds apps/site/dist
```

Both first build the wasm and evaluate the example that the site shows. After
a change to a crate, `mise run wasm` updates a running `site-dev`. The version
of wasm-bindgen in `mise.toml` and the one in `Cargo.lock` have to be the same.

A push to `master` that changes the site or a crate deploys it to
[fluxfoil.rising.sh](https://fluxfoil.rising.sh), through
`.github/workflows/deploy.yml` and `apps/site/wrangler.jsonc`.

## Adding a monitor

1. Add a capture reaction to `targets.toml`, or a threshold reaction to
   `thresholds.toml`. Add the element to `elements.toml` when it is new.
2. For a capture reaction, download the target's neutron file from
   [ENDF/B-VIII.0](https://www.nndc.bnl.gov/endf-b8.0/zips/ENDF-B-VIII.0_neutrons.zip).
   For both kinds, download the product's gamma lines from the LiveChart address
   in `tools/decay.py`.
3. Write both tables again. Each script writes the whole table, so its folder
   needs the files of every target.

```bash
python3 -I tools/resonances.py ENDF_DIR > crates/fluxfoil/data/resonances.toml
python3 -I tools/decay.py LIVECHART_DIR > crates/fluxfoil/data/decay.toml
```

A test fails when a target has no element or its product has no decay data.
