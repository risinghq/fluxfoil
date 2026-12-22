use anstream::println;
use fluxfoil::catalogue::Catalogue;

use crate::ui::{HEADING, figure};

pub fn list() -> Result<(), String> {
    println!(
        "{HEADING}{:8}{:9}{:>18}{:>18}{:>19}  lines, keV{HEADING:#}",
        "target", "product", "σ0, barn", "I0, barn", "Er, eV"
    );
    for target in Catalogue::built_in().targets() {
        let lines: Vec<String> = target.lines_kev.iter().map(|e| format!("{e:.1}")).collect();
        println!(
            "{:8}{:9}{:>18}{:>18}{:>19}  {}",
            target.name,
            target.product,
            figure(&target.thermal),
            figure(&target.integral),
            figure(&target.effective_energy_ev),
            lines.join(", ")
        );
    }
    Ok(())
}
