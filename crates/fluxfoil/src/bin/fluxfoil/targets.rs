use anstream::println;
use fluxfoil::catalogue::{Catalogue, Reaction, Target};

use crate::ui::{HEADING, figure};

pub fn list() -> Result<(), String> {
    println!(
        "{HEADING}{:14}{:9}{:>18}{:>18}{:>19}  lines, keV{HEADING:#}",
        "capture", "product", "σ0, barn", "I0, barn", "Er, eV"
    );
    for target in Catalogue::built_in().targets() {
        if let Reaction::Capture(capture) = &target.reaction {
            println!(
                "{:14}{:9}{:>18}{:>18}{:>19}  {}",
                target.name,
                target.product,
                figure(&capture.thermal),
                figure(&capture.integral),
                figure(&capture.effective_energy_ev),
                lines(target)
            );
        }
    }
    println!(
        "\n{HEADING}{:14}{:9}{:>18}{:>18}  lines, keV{HEADING:#}",
        "threshold", "product", "mean σ, barn", "median, MeV"
    );
    for target in Catalogue::built_in().targets() {
        if let Reaction::Threshold(threshold) = &target.reaction {
            println!(
                "{:14}{:9}{:>18}{:>18}  {}",
                target.name,
                target.product,
                figure(&threshold.average),
                threshold
                    .median_mev
                    .map_or(String::new(), |mev| format!("{mev:.2}")),
                lines(target)
            );
        }
    }
    Ok(())
}

fn lines(target: &Target) -> String {
    let lines: Vec<String> = target.lines_kev.iter().map(|e| format!("{e:.1}")).collect();
    lines.join(", ")
}
