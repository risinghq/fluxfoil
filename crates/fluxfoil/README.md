# fluxfoil

The `fluxfoil` command gives the thermal and epithermal neutron flux of an
irradiation position from activated monitors and their gamma spectra. This
crate is both the command and the library it is built on. The manual is in the
[repository](https://github.com/risinghq/fluxfoil).

## Library

Turn off the default `cli` feature to link the library without the command's
dependencies:

```toml
fluxfoil = { git = "https://github.com/risinghq/fluxfoil", default-features = false }
```

`evaluate` takes a parsed input file and a function that returns the text of a
spectrum by its name, so the caller decides where the spectra come from:

```no_run
use fluxfoil::{Error, Irradiation, evaluate};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let input = Irradiation::parse(&std::fs::read_to_string("irradiation.toml")?)?;
    let result = evaluate(&input, |name| {
        std::fs::read_to_string(name).map_err(|e| Error::new(e.to_string()))
    })?;
    println!("{:.3e} /cm² s", result.flux.thermal.value);
    Ok(())
}
```
