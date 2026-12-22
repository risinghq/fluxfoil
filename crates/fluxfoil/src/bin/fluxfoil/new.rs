use std::fs::OpenOptions;
use std::io::Write;
use std::path::Path;

use crate::ui;

const TEMPLATE: &str = include_str!("irradiation.toml");

pub fn new(file: &Path) -> Result<(), String> {
    OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(file)
        .and_then(|mut f| f.write_all(TEMPLATE.as_bytes()))
        .map_err(|e| format!("{}: {e}", file.display()))?;
    ui::notice(format_args!(
        "wrote {0}; fill it in, then `fluxfoil run {0}`",
        file.display()
    ));
    Ok(())
}
