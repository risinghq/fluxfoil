use std::fs;
use std::path::Path;

use anstream::println;
use fluxfoil::{
    Error, Evaluation, FastSpectrum, FluxReport, Irradiation, MonitorReport, Share, Uncertain,
};

use crate::ui::{self, HEADING, figure};

const BUDGET_LINES: usize = 5;

pub fn run(file: &Path, json: bool) -> Result<(), String> {
    let text = fs::read_to_string(file).map_err(|e| format!("{}: {e}", file.display()))?;
    let input = Irradiation::parse(&text).map_err(|e| format!("{}: {e}", file.display()))?;
    let folder = file.parent().unwrap_or(Path::new(""));
    let load = |name: &str| fs::read(folder.join(name)).map_err(|e| Error::new(e.to_string()));
    let evaluation = fluxfoil::evaluate(&input, load).map_err(|e| e.to_string())?;

    for warning in &evaluation.warnings {
        ui::warn(warning);
    }
    if json {
        let json = serde_json::to_string_pretty(&evaluation).map_err(|e| e.to_string())?;
        println!("{json}");
    } else {
        print(&evaluation);
    }
    Ok(())
}

fn print(evaluation: &Evaluation) {
    println!("{HEADING}{}{HEADING:#}\n", evaluation.name);
    flux(&evaluation.flux);
    for other in &evaluation.alternatives {
        println!("\n{HEADING}Another solution that fits{HEADING:#}");
        flux(other);
    }
    fission(&evaluation.monitors);
    if let Some(fast) = &evaluation.fast {
        spectrum(fast);
    }
    println!("\n{HEADING}Uncertainty{HEADING:#}");
    budget("thermal", &evaluation.flux.thermal_budget);
    budget("epithermal", &evaluation.flux.epithermal_budget);
    if let Some(fast) = &evaluation.fast {
        budget("fast", &fast.budget);
    }

    println!("\n{HEADING}Monitors{HEADING:#}");
    for (i, monitor) in evaluation.monitors.iter().enumerate() {
        print_monitor(monitor, evaluation.flux.residuals[i]);
    }

    let curve = &evaluation.efficiency;
    let fit = curve
        .reduced_chi_squared
        .map_or(String::new(), |chi| format!(", reduced χ² {chi:.1}"));
    println!(
        "\n{HEADING}Efficiency{HEADING:#} degree {}{fit}",
        curve.degree
    );
    for point in &curve.points {
        println!(
            "  {:7.1} keV  {:.5}  {:+.2} % from the curve, ± {:.2} %{}",
            point.energy_kev,
            point.efficiency,
            100.0 * point.deviation,
            100.0 * point.deviation_sigma,
            kept(point.coincidence.as_ref())
        );
    }
}

fn flux(flux: &FluxReport) {
    println!("  thermal     {} /cm² s", figure(&flux.thermal));
    println!("  epithermal  {} /cm² s", figure(&flux.epithermal));
    println!("  ratio       {}", figure(&flux.ratio));
    println!("  alpha       {}", figure(&flux.alpha));
}

/// The share of the counts that stays in a peak, where it is known.
fn kept(coincidence: Option<&Uncertain>) -> String {
    coincidence.map_or(String::new(), |kept| {
        format!(", {:.1} % kept in the peak", 100.0 * kept.value)
    })
}

fn fission(monitors: &[MonitorReport]) {
    let fast: Vec<_> = monitors
        .iter()
        .filter_map(|m| Some((&m.target, m.fast.as_ref()?)))
        .collect();
    if fast.is_empty() {
        return;
    }
    println!("\n{HEADING}Fast flux if every neutron came straight from fission{HEADING:#}");
    let width = fast.iter().map(|(target, _)| target.len()).max();
    let width = width.unwrap_or_default();
    for (target, fast) in fast {
        let median = fast
            .median_mev
            .map_or(String::new(), |mev| format!(", half above {mev:.1} MeV"));
        println!("  {target:width$}  {} /cm² s{median}", figure(&fast.flux));
    }
}

fn spectrum(fast: &FastSpectrum) {
    let fit = fast
        .reduced_chi_squared
        .map_or(String::new(), |chi| format!(" reduced χ² {chi:.1}"));
    println!("\n{HEADING}Fast flux{HEADING:#}{fit}");
    println!(
        "  above {:.0} MeV  {} /cm² s",
        fast.above_mev,
        figure(&fast.flux)
    );
    for group in &fast.groups {
        println!(
            "  {:4} to {:4} MeV  {} /cm² s",
            group.low_mev,
            group.high_mev,
            figure(&group.flux)
        );
    }
}

fn budget(name: &str, shares: &[Share]) {
    println!("  {name}");
    let counted = shares.iter().filter(|share| share.fraction >= 0.01);
    for share in counted.take(BUDGET_LINES) {
        println!("    {:3.0} %  {}", 100.0 * share.fraction, share.source);
    }
}

fn print_monitor(monitor: &MonitorReport, residual: Option<f64>) {
    println!(
        "  {HEADING}{}{HEADING:#} ({})",
        monitor.name, monitor.target
    );
    for line in &monitor.lines {
        let channels = line.peak.summed.as_ref().map_or(String::new(), |summed| {
            format!(" in {} to {}", summed.region.first, summed.region.last)
        });
        println!(
            "    {:.1} keV  {:.0} ± {:.0} counts{channels}, {} Bq{}",
            line.energy_kev,
            line.peak.net,
            line.peak.net_sigma,
            figure(&line.activity),
            kept(line.coincidence.as_ref())
        );
    }
    println!("    activity at the end  {} Bq", figure(&monitor.activity));
    println!("    reactions per atom   {} /s", figure(&monitor.rate));
    if let Some(shielding) = &monitor.shielding {
        println!(
            "    self-shielding       thermal {:.4}, resonance {:.4}",
            shielding.thermal.value, shielding.resonance.value
        );
    }
    if let Some(cadmium) = &monitor.cadmium {
        println!("    under cadmium        {}", figure(cadmium));
    }
    if let Some(residual) = residual {
        println!("    from the fit         {residual:+.1} standard uncertainties");
    }
}
