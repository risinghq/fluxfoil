//! Counts that a full-energy peak loses or gains because photons of one decay
//! reach the detector together.
//!
//! docs/theory.md, "Coincidence summing", has the equations.

use serde::Deserialize;

use crate::catalogue::{Catalogue, Decay};
use crate::crystal::Crystal;
use crate::uncertain::Uncertain;

/// Relative uncertainty of a total efficiency from the crystal's size.
const TOTAL_SPREAD: f64 = 0.15;
/// How far the energy of a line may be from its transition.
const SAME_LINE_KEV: f64 = 0.2;
/// How far apart two transitions to the same final state may put its energy.
const SAME_END_KEV: f64 = 2.0;
const ANNIHILATION_KEV: f64 = 511.0;

/// A level of the daughter. Every level comes after those it decays to.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Level {
    pub kev: f64,
    /// Decays of the parent that go straight to it, per decay.
    pub fed: f64,
    /// Those of them that emit a positron.
    #[serde(default)]
    pub positrons: f64,
    pub gammas: Vec<Gamma>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Gamma {
    pub kev: f64,
    /// Fraction of the exits from its level, conversion electrons included.
    pub share: f64,
    /// Conversion electrons per photon.
    pub conversion: f64,
    /// Index of the level it leads to. None when nothing follows in time.
    pub to: Option<usize>,
}

/// `decay` with the share of each line's counts that stays in its peak.
/// `peak` is the full-energy efficiency. Nothing changes for a nuclide without
/// a decay scheme.
pub fn applied(
    catalogue: &Catalogue,
    crystal: &Crystal,
    nuclide: &str,
    decay: &Decay,
    peak: impl Fn(f64) -> f64,
) -> Decay {
    let mut decay = decay.clone();
    let Some(levels) = catalogue.levels(nuclide) else {
        return decay;
    };
    let [kept, more, less] = [1.0, 1.0 + TOTAL_SPREAD, 1.0 - TOTAL_SPREAD]
        .map(|scale| kept(levels, |kev| scale * crystal.total(kev), &peak));
    let energies: Vec<f64> = levels
        .iter()
        .flat_map(|level| level.gammas.iter().map(|gamma| gamma.kev))
        .collect();
    for line in &mut decay.lines {
        let away = |i: &usize| (energies[*i] - line.energy_kev).abs();
        let nearest = (0..energies.len())
            .min_by(|a, b| away(a).total_cmp(&away(b)))
            .filter(|i| away(i) <= SAME_LINE_KEV);
        if let Some(i) = nearest {
            let slope = (more[i] - less[i]) / 2.0;
            line.kept = Uncertain::new(kept[i], slope, "total efficiency");
        }
    }
    decay
}

/// A gamma as the detector meets it.
struct Exit {
    /// The level it leads to, or one of the places after the levels where a
    /// decay ends: the ground state and any long-lived level.
    to: usize,
    share: f64,
    /// Chance that it is taken and leaves no signal.
    missed: f64,
    /// Chance that it is taken and leaves all its energy.
    caught: f64,
}

/// For each gamma of each level in turn, the counts in its peak over those
/// without summing.
fn kept(levels: &[Level], total: impl Fn(f64) -> f64, peak: impl Fn(f64) -> f64) -> Vec<f64> {
    let mut ends: Vec<f64> = Vec::new();
    let mut exits: Vec<Vec<Exit>> = Vec::new();
    for level in levels {
        let exit = |gamma: &Gamma| {
            let photons = gamma.share / (1.0 + gamma.conversion);
            Exit {
                to: gamma
                    .to
                    .unwrap_or_else(|| levels.len() + end_place(&mut ends, level.kev - gamma.kev)),
                share: gamma.share,
                missed: gamma.share - photons * total(gamma.kev),
                caught: photons * peak(gamma.kev),
            }
        };
        exits.push(level.gammas.iter().map(exit).collect());
    }
    let places = levels.len() + ends.len();

    // The chance to go from a level to the end of the decay without a signal.
    let mut silent = vec![0.0; levels.len()];
    silent.resize(places, 1.0);
    // The chance to go from one place to another with all the energy absorbed.
    let mut absorbed = vec![vec![0.0; places]; places];
    for (i, exits) in exits.iter().enumerate() {
        let mut row = vec![0.0; places];
        for exit in exits {
            silent[i] += exit.missed * silent[exit.to];
            row[exit.to] += exit.caught;
            for (sum, onward) in row.iter_mut().zip(&absorbed[exit.to]) {
                *sum += exit.caught * onward;
            }
        }
        absorbed[i] = row;
    }

    // How often each place is reached, and how often without a signal before.
    let mut reached: Vec<f64> = levels.iter().map(|level| level.fed).collect();
    reached.resize(places, 0.0);
    let annihilation = 2.0 * total(ANNIHILATION_KEV);
    let mut unseen = reached.clone();
    for (unseen, level) in unseen.iter_mut().zip(levels) {
        *unseen -= annihilation * level.positrons;
    }
    for (i, exits) in exits.iter().enumerate().rev() {
        for exit in exits {
            reached[exit.to] += reached[i] * exit.share;
            unseen[exit.to] += unseen[i] * exit.missed;
        }
    }

    let mut found = Vec::new();
    for (i, exits) in exits.iter().enumerate() {
        for exit in exits {
            let alone = reached[i] * exit.caught;
            let together = unseen[i] * absorbed[i][exit.to] * silent[exit.to];
            found.push(if alone > 0.0 { together / alone } else { 1.0 });
        }
    }
    found
}

/// The index of the final state at `kev`, which joins `ends` when it is new.
fn end_place(ends: &mut Vec<f64>, kev: f64) -> usize {
    let known = ends.iter().position(|end| (end - kev).abs() < SAME_END_KEV);
    known.unwrap_or_else(|| {
        ends.push(kev);
        ends.len() - 1
    })
}
