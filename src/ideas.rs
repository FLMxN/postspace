//! Ideology matching.
//!
//! The table is declarative: an idea matches when all of its conditions
//! hold, each one a comparison against an axis value (or its absolute
//! value, for axes where the direction does not matter).
//!
//! The five axes say nothing about which religion a person belongs to, so the
//! table carries a single `religious traditionalist` label instead of
//! mutually exclusive Catholic/Muslim/pagan ones that one traditionalist
//! vector cannot tell apart. The same flattening holds for every other
//! distinction the axes lose, and it gets worse as axes are merged.
//!
//! Thresholds are regridded, not hand-placed: the boxes were fitted around
//! clusters of reference figures in the old seven-axis space, and merging
//! axes moves those figures, so `scripts/regrid_ideas.py` rebuilds each box as
//! the bounding box of the figures the idea used to cover. Re-run it after
//! changing the axis set or the figure roster, then re-check `cargo test`.
//!
//! `scripts/convert_ideas.py` mirrors the table into `src/rust-data.js`
//! so the web build and the CLI cannot drift apart.

use crate::axis::Axis;

const EPSILON: f64 = 1e-9;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Cmp {
    Lt,
    Le,
    Gt,
    Ge,
}

pub type Cond = (usize, bool, Cmp, f64);

pub struct Idea {
    pub name: &'static str,
    pub family: &'static str,
    pub conds: &'static [Cond],
}

pub const IDEAS: &[Idea] = &[
    Idea { name: "neoreactionary (NRx)", family: "Neoreaction / Dark Enlightenment", conds: &[(0, false, Cmp::Ge, 0.20), (0, false, Cmp::Lt, 1.00), (1, false, Cmp::Ge, -0.95), (1, false, Cmp::Lt, -0.28), (2, false, Cmp::Ge, -0.50), (2, false, Cmp::Lt, -0.20), (3, false, Cmp::Ge, 0.15), (3, false, Cmp::Lt, 0.75), (4, false, Cmp::Ge, 0.05), (4, false, Cmp::Lt, 0.85)] },
    Idea { name: "Moldbuggian neocameralist", family: "Neoreaction / Dark Enlightenment", conds: &[(0, false, Cmp::Gt, 0.40), (1, false, Cmp::Lt, -0.80), (2, false, Cmp::Lt, -0.80)] },
    Idea { name: "Landian accelerationist", family: "Neoreaction / Dark Enlightenment", conds: &[(0, false, Cmp::Gt, 0.65), (1, false, Cmp::Lt, -0.62), (2, false, Cmp::Gt, 0.07), (2, false, Cmp::Lt, 0.17), (3, false, Cmp::Gt, 0.30)] },
    Idea { name: "Dark Enlightenment techno-monarchist", family: "Neoreaction / Dark Enlightenment", conds: &[(0, false, Cmp::Gt, 0.55), (1, false, Cmp::Lt, -0.85), (2, false, Cmp::Ge, 0.75)] },
    Idea { name: "Bronze Age mindset (BAPist)", family: "Neoreaction / Dark Enlightenment", conds: &[(0, true, Cmp::Lt, 0.20), (1, false, Cmp::Ge, -0.98), (1, false, Cmp::Lt, -0.88), (2, false, Cmp::Ge, -0.60), (2, false, Cmp::Lt, -0.50), (3, false, Cmp::Ge, 0.75), (3, false, Cmp::Lt, 0.85), (4, false, Cmp::Ge, 0.35), (4, false, Cmp::Lt, 0.45)] },
    Idea { name: "Hoppean", family: "Neoreaction / Dark Enlightenment", conds: &[(0, false, Cmp::Ge, 0.90), (0, false, Cmp::Lt, 1.00), (1, false, Cmp::Ge, -0.80), (1, false, Cmp::Lt, -0.70), (2, false, Cmp::Ge, -0.43), (2, false, Cmp::Lt, -0.33), (3, false, Cmp::Ge, 0.15), (3, false, Cmp::Lt, 0.25), (4, false, Cmp::Ge, 0.25), (4, false, Cmp::Lt, 0.35)] },
    Idea { name: "reactionary conservative", family: "Neoreaction / Dark Enlightenment", conds: &[(0, false, Cmp::Ge, -0.90), (0, false, Cmp::Lt, 0.30), (1, false, Cmp::Ge, -1.00), (1, false, Cmp::Lt, -0.67), (2, false, Cmp::Ge, -0.93), (2, false, Cmp::Lt, -0.28), (3, false, Cmp::Ge, -0.65), (3, false, Cmp::Lt, 1.00), (4, false, Cmp::Ge, -0.25), (4, false, Cmp::Lt, 0.95)] },
    Idea { name: "anarcho-capitalist", family: "Libertarian / crypto / exit", conds: &[(0, false, Cmp::Ge, 0.80), (0, false, Cmp::Lt, 1.00), (1, false, Cmp::Ge, 0.48), (1, false, Cmp::Lt, 0.75), (2, false, Cmp::Ge, -0.08), (2, false, Cmp::Lt, 0.35), (3, false, Cmp::Ge, -0.65), (3, false, Cmp::Lt, -0.15), (4, false, Cmp::Ge, -0.45), (4, false, Cmp::Lt, 0.65)] },
    Idea { name: "voluntaryist", family: "Libertarian / crypto / exit", conds: &[(0, false, Cmp::Ge, 0.80), (0, false, Cmp::Lt, 1.00), (1, false, Cmp::Ge, 0.48), (1, false, Cmp::Lt, 0.75), (2, false, Cmp::Ge, -0.08), (2, false, Cmp::Lt, 0.35), (3, false, Cmp::Ge, -0.65), (3, false, Cmp::Lt, -0.15), (4, false, Cmp::Ge, -0.45), (4, false, Cmp::Lt, 0.65)] },
    Idea { name: "crypto-anarchist", family: "Libertarian / crypto / exit", conds: &[(0, false, Cmp::Ge, 0.75), (0, false, Cmp::Lt, 0.95), (1, false, Cmp::Ge, 0.05), (1, false, Cmp::Lt, 0.82), (2, false, Cmp::Ge, 0.15), (2, false, Cmp::Lt, 0.55), (3, false, Cmp::Ge, -0.45), (3, false, Cmp::Lt, -0.15), (4, false, Cmp::Ge, -0.15), (4, false, Cmp::Lt, 0.35)] },
    Idea { name: "cyber-libertarian", family: "Libertarian / crypto / exit", conds: &[(0, false, Cmp::Ge, 0.75), (0, false, Cmp::Lt, 0.95), (1, false, Cmp::Ge, 0.05), (1, false, Cmp::Lt, 0.82), (2, false, Cmp::Ge, 0.15), (2, false, Cmp::Lt, 0.55), (3, false, Cmp::Ge, -0.35), (3, false, Cmp::Lt, -0.15), (4, false, Cmp::Ge, -0.15), (4, false, Cmp::Lt, 0.35)] },
    Idea { name: "seasteader / exit advocate", family: "Libertarian / crypto / exit", conds: &[(0, false, Cmp::Ge, 0.75), (0, false, Cmp::Lt, 0.90), (1, false, Cmp::Ge, 0.65), (1, false, Cmp::Lt, 0.82), (2, false, Cmp::Ge, 0.25), (2, false, Cmp::Lt, 0.55), (3, false, Cmp::Ge, -0.45), (3, false, Cmp::Lt, -0.25), (4, false, Cmp::Ge, 0.15), (4, false, Cmp::Lt, 0.35)] },
    Idea { name: "paleolibertarian", family: "Libertarian / crypto / exit", conds: &[(0, false, Cmp::Ge, 0.75), (1, false, Cmp::Gt, 0.15), (2, false, Cmp::Lt, -0.65)] },
    Idea { name: "mutualist", family: "Libertarian / crypto / exit", conds: &[(0, false, Cmp::Ge, -0.90), (0, false, Cmp::Lt, -0.30), (1, false, Cmp::Ge, 0.67), (1, false, Cmp::Lt, 0.95), (2, false, Cmp::Ge, -0.15), (2, false, Cmp::Lt, 0.62), (3, false, Cmp::Ge, -0.65), (3, false, Cmp::Lt, 0.75), (4, false, Cmp::Ge, -0.45), (4, false, Cmp::Le, 1.00)] },
    Idea { name: "Georgist", family: "Libertarian / crypto / exit", conds: &[(0, true, Cmp::Lt, 0.20), (1, false, Cmp::Ge, 0.60), (1, false, Cmp::Lt, 0.70), (2, false, Cmp::Ge, 0.60), (2, false, Cmp::Lt, 0.70), (3, false, Cmp::Ge, -0.45), (3, false, Cmp::Lt, -0.35), (4, false, Cmp::Ge, -0.25), (4, false, Cmp::Lt, -0.15)] },
    Idea { name: "egoist / Stirnerite", family: "Libertarian / crypto / exit", conds: &[(0, true, Cmp::Lt, 0.55), (1, false, Cmp::Ge, -0.08), (1, false, Cmp::Lt, 0.70), (2, false, Cmp::Ge, -0.10), (2, false, Cmp::Lt, 0.17), (3, false, Cmp::Ge, -0.45), (3, false, Cmp::Le, 1.00), (4, false, Cmp::Ge, 0.15), (4, false, Cmp::Lt, 0.95)] },
    Idea { name: "techno-authoritarian libertarian", family: "Libertarian / crypto / exit", conds: &[(0, false, Cmp::Ge, 0.85), (0, false, Cmp::Lt, 0.95), (1, false, Cmp::Ge, -0.38), (1, false, Cmp::Lt, 0.15), (2, false, Cmp::Ge, 0.15), (2, false, Cmp::Lt, 0.30), (3, false, Cmp::Ge, -0.25), (3, false, Cmp::Lt, 0.95), (4, false, Cmp::Ge, -0.15), (4, false, Cmp::Lt, 0.80)] },
    Idea { name: "classical liberal conservative", family: "Libertarian / crypto / exit", conds: &[(0, false, Cmp::Gt, 0.35), (1, false, Cmp::Gt, -0.05), (2, false, Cmp::Lt, -0.55)] },
    Idea { name: "traditional liberal", family: "Libertarian / crypto / exit", conds: &[(0, false, Cmp::Gt, 0.70), (1, false, Cmp::Gt, 0.20), (2, false, Cmp::Le, -0.50)] },
    Idea { name: "anarcho-communist", family: "Left-anarchist / post-left", conds: &[(0, false, Cmp::Ge, -0.80), (0, false, Cmp::Lt, -0.70), (1, false, Cmp::Ge, 0.85), (1, false, Cmp::Lt, 0.95), (2, false, Cmp::Ge, 0.45), (2, false, Cmp::Lt, 0.55), (3, false, Cmp::Ge, -0.25), (3, false, Cmp::Lt, -0.15), (4, false, Cmp::Ge, 0.05), (4, false, Cmp::Lt, 0.15)] },
    Idea { name: "anarcho-syndicalist", family: "Left-anarchist / post-left", conds: &[(0, false, Cmp::Ge, -0.80), (0, false, Cmp::Lt, -0.55), (1, false, Cmp::Ge, 0.67), (1, false, Cmp::Lt, 0.95), (2, false, Cmp::Ge, 0.42), (2, false, Cmp::Lt, 0.55), (3, false, Cmp::Ge, -0.25), (3, false, Cmp::Lt, 0.35), (4, false, Cmp::Ge, 0.05), (4, false, Cmp::Lt, 0.35)] },
    Idea { name: "council communist", family: "Left-anarchist / post-left", conds: &[(0, false, Cmp::Ge, -0.80), (0, false, Cmp::Lt, -0.70), (1, false, Cmp::Ge, 0.85), (1, false, Cmp::Lt, 0.95), (2, false, Cmp::Ge, 0.45), (2, false, Cmp::Lt, 0.55), (3, false, Cmp::Ge, -0.25), (3, false, Cmp::Lt, -0.15), (4, false, Cmp::Ge, 0.05), (4, false, Cmp::Lt, 0.15)] },
    Idea { name: "platformist", family: "Left-anarchist / post-left", conds: &[(0, false, Cmp::Ge, -0.80), (0, false, Cmp::Lt, -0.60), (1, false, Cmp::Ge, 0.70), (1, false, Cmp::Lt, 0.95), (2, false, Cmp::Ge, 0.42), (2, false, Cmp::Lt, 0.55), (3, false, Cmp::Ge, -0.25), (3, false, Cmp::Lt, 0.25), (4, false, Cmp::Ge, 0.05), (4, false, Cmp::Lt, 0.25)] },
    Idea { name: "insurrectionist anarchist", family: "Left-anarchist / post-left", conds: &[(0, false, Cmp::Ge, -0.65), (0, false, Cmp::Lt, -0.55), (1, false, Cmp::Ge, 0.85), (1, false, Cmp::Lt, 0.95), (2, false, Cmp::Ge, 0.00), (2, false, Cmp::Lt, 0.10), (3, false, Cmp::Ge, 0.65), (3, false, Cmp::Lt, 0.75), (4, false, Cmp::Ge, 0.75), (4, false, Cmp::Lt, 0.85)] },
    Idea { name: "situationist / post-leftist", family: "Left-anarchist / post-left", conds: &[(0, false, Cmp::Ge, -0.80), (0, false, Cmp::Lt, -0.55), (1, false, Cmp::Ge, 0.67), (1, false, Cmp::Lt, 0.95), (2, false, Cmp::Ge, 0.00), (2, false, Cmp::Lt, 0.55), (3, false, Cmp::Ge, -0.25), (3, false, Cmp::Lt, 0.75), (4, false, Cmp::Ge, 0.05), (4, false, Cmp::Lt, 0.85)] },
    Idea { name: "democratic confederalist (Öcalan-style)", family: "Left-anarchist / post-left", conds: &[(0, false, Cmp::Ge, -0.80), (0, false, Cmp::Lt, -0.70), (1, false, Cmp::Ge, 0.85), (1, false, Cmp::Lt, 0.95), (2, false, Cmp::Ge, 0.45), (2, false, Cmp::Lt, 0.55), (3, false, Cmp::Ge, -0.25), (3, false, Cmp::Lt, -0.15), (4, false, Cmp::Ge, 0.05), (4, false, Cmp::Lt, 0.15)] },
    Idea { name: "communalist (Bookchin-style)", family: "Left-anarchist / post-left", conds: &[(0, false, Cmp::Ge, -0.80), (0, false, Cmp::Lt, -0.55), (1, false, Cmp::Ge, 0.67), (1, false, Cmp::Lt, 0.95), (2, false, Cmp::Ge, 0.42), (2, false, Cmp::Lt, 0.55), (3, false, Cmp::Ge, -0.25), (3, false, Cmp::Lt, 0.35), (4, false, Cmp::Ge, 0.05), (4, false, Cmp::Lt, 0.35)] },
    Idea { name: "social ecologist", family: "Left-anarchist / post-left", conds: &[(0, false, Cmp::Ge, -0.80), (0, false, Cmp::Lt, -0.55), (1, false, Cmp::Ge, 0.67), (1, false, Cmp::Lt, 0.95), (2, false, Cmp::Ge, 0.42), (2, false, Cmp::Lt, 0.55), (3, false, Cmp::Ge, -0.25), (3, false, Cmp::Lt, 0.35), (4, false, Cmp::Ge, 0.05), (4, false, Cmp::Lt, 0.35)] },
    Idea { name: "anti-work / post-work advocate", family: "Left-anarchist / post-left", conds: &[(0, false, Cmp::Lt, -0.40), (1, false, Cmp::Gt, 0.55), (2, false, Cmp::Gt, 0.50)] },
    Idea { name: "anarcho-primitivist", family: "Anarcho-primitivism / anti-civ / deep green", conds: &[(0, false, Cmp::Ge, -0.90), (0, false, Cmp::Lt, -0.80), (1, false, Cmp::Ge, 0.60), (1, false, Cmp::Lt, 0.70), (2, false, Cmp::Ge, -0.58), (2, false, Cmp::Lt, -0.48), (3, false, Cmp::Ge, -0.25), (3, false, Cmp::Lt, -0.15), (4, false, Cmp::Ge, 0.85), (4, false, Cmp::Lt, 0.95)] },
    Idea { name: "anti-civ rewilding advocate", family: "Anarcho-primitivism / anti-civ / deep green", conds: &[(0, false, Cmp::Ge, -0.90), (0, false, Cmp::Lt, -0.80), (1, false, Cmp::Ge, 0.60), (1, false, Cmp::Lt, 0.70), (2, false, Cmp::Ge, -0.58), (2, false, Cmp::Lt, -0.48), (3, false, Cmp::Ge, -0.25), (3, false, Cmp::Lt, -0.15), (4, false, Cmp::Ge, 0.85), (4, false, Cmp::Lt, 0.95)] },
    Idea { name: "neo-Luddite", family: "Anarcho-primitivism / anti-civ / deep green", conds: &[(0, false, Cmp::Ge, -0.90), (0, false, Cmp::Lt, -0.80), (1, false, Cmp::Ge, 0.60), (1, false, Cmp::Lt, 0.70), (2, false, Cmp::Ge, -0.58), (2, false, Cmp::Lt, -0.48), (3, false, Cmp::Ge, -0.25), (3, false, Cmp::Lt, -0.15), (4, false, Cmp::Ge, 0.85), (4, false, Cmp::Lt, 0.95)] },
    Idea { name: "deep ecologist / Earth First!-style", family: "Anarcho-primitivism / anti-civ / deep green", conds: &[(0, false, Cmp::Le, -0.50), (1, false, Cmp::Gt, 0.55), (2, false, Cmp::Gt, -0.20), (2, false, Cmp::Lt, -0.10)] },
    Idea { name: "left accelerationist", family: "Accelerationism / futures", conds: &[(0, false, Cmp::Le, -0.50), (1, false, Cmp::Gt, 0.40), (2, false, Cmp::Gt, 0.62)] },
    Idea { name: "FALGSC (fully automated luxury gay space communist)", family: "Accelerationism / futures", conds: &[(0, false, Cmp::Lt, -0.60), (1, false, Cmp::Gt, 0.40), (2, false, Cmp::Gt, 0.70)] },
    Idea { name: "post-scarcity communist", family: "Accelerationism / futures", conds: &[(0, false, Cmp::Lt, -0.60), (1, false, Cmp::Gt, 0.10), (2, false, Cmp::Ge, 0.55)] },
    Idea { name: "techno-socialist", family: "Accelerationism / futures", conds: &[(0, false, Cmp::Le, -0.50), (1, false, Cmp::Gt, 0.10), (2, false, Cmp::Ge, 0.55)] },
    Idea { name: "singularitarian", family: "Accelerationism / futures", conds: &[(0, false, Cmp::Ge, -0.15), (0, false, Cmp::Lt, 0.95), (1, false, Cmp::Ge, -0.38), (1, false, Cmp::Lt, 0.70), (2, false, Cmp::Ge, 0.15), (2, false, Cmp::Lt, 0.85), (3, false, Cmp::Ge, -0.45), (3, false, Cmp::Lt, 0.95), (4, false, Cmp::Ge, -0.25), (4, false, Cmp::Lt, 0.80)] },
    Idea { name: "anarcho-transhumanist", family: "Accelerationism / futures", conds: &[(1, false, Cmp::Gt, 0.80), (2, false, Cmp::Gt, 0.80)] },
    Idea { name: "technocratic transhumanist", family: "Accelerationism / futures", conds: &[(1, false, Cmp::Lt, -0.32), (2, false, Cmp::Gt, 0.80)] },
    Idea { name: "cyberocracy advocate / AI-state", family: "Accelerationism / futures", conds: &[(1, false, Cmp::Lt, -0.53), (2, false, Cmp::Gt, 0.35)] },
    Idea { name: "techno-feudalist", family: "Accelerationism / futures", conds: &[(0, false, Cmp::Gt, 0.55), (1, false, Cmp::Lt, -0.57), (2, false, Cmp::Gt, 0.40)] },
    Idea { name: "neocameralist", family: "Accelerationism / futures", conds: &[(0, false, Cmp::Ge, 0.50), (0, false, Cmp::Lt, 1.00), (1, false, Cmp::Ge, -0.82), (1, false, Cmp::Lt, -0.70), (2, false, Cmp::Ge, -0.45), (2, false, Cmp::Lt, -0.33), (3, false, Cmp::Ge, 0.15), (3, false, Cmp::Lt, 0.35), (4, false, Cmp::Ge, 0.25), (4, false, Cmp::Lt, 0.55)] },
    Idea { name: "xenofeminist", family: "Accelerationism / futures", conds: &[(1, false, Cmp::Gt, 0.38), (2, false, Cmp::Gt, 0.70)] },
    Idea { name: "cyberfeminist", family: "Accelerationism / futures", conds: &[(1, false, Cmp::Gt, 0.35), (2, false, Cmp::Gt, 0.60)] },
    Idea { name: "post-genderist", family: "Accelerationism / futures", conds: &[(0, false, Cmp::Ge, -0.45), (0, false, Cmp::Lt, -0.35), (1, false, Cmp::Ge, 0.70), (1, false, Cmp::Lt, 0.80), (2, false, Cmp::Ge, 0.63), (2, false, Cmp::Lt, 0.73), (3, false, Cmp::Ge, 0.25), (3, false, Cmp::Lt, 0.35), (4, false, Cmp::Ge, -0.25), (4, false, Cmp::Lt, -0.15)] },
    Idea { name: "ecomodernist", family: "Green-tech / governance futures", conds: &[(0, false, Cmp::Ge, 0.75), (0, false, Cmp::Lt, 0.95), (1, false, Cmp::Ge, 0.72), (1, false, Cmp::Lt, 0.98), (2, false, Cmp::Ge, 0.40), (2, false, Cmp::Lt, 0.55), (3, false, Cmp::Ge, -0.55), (3, false, Cmp::Lt, -0.25), (4, false, Cmp::Ge, -0.65), (4, false, Cmp::Lt, 0.35)] },
    Idea { name: "solarpunk", family: "Green-tech / governance futures", conds: &[(0, false, Cmp::Ge, -0.45), (0, false, Cmp::Lt, -0.35), (1, false, Cmp::Ge, 0.70), (1, false, Cmp::Lt, 0.80), (2, false, Cmp::Ge, 0.63), (2, false, Cmp::Lt, 0.73), (3, false, Cmp::Ge, 0.25), (3, false, Cmp::Lt, 0.35), (4, false, Cmp::Ge, -0.25), (4, false, Cmp::Lt, -0.15)] },
    Idea { name: "lunarpunk", family: "Green-tech / governance futures", conds: &[(0, false, Cmp::Ge, -0.45), (0, false, Cmp::Lt, -0.35), (1, false, Cmp::Ge, 0.70), (1, false, Cmp::Lt, 0.80), (2, false, Cmp::Ge, 0.63), (2, false, Cmp::Lt, 0.73), (3, false, Cmp::Ge, 0.25), (3, false, Cmp::Lt, 0.35), (4, false, Cmp::Ge, -0.25), (4, false, Cmp::Lt, -0.15)] },
    Idea { name: "degrowth advocate", family: "Green-tech / governance futures", conds: &[(0, false, Cmp::Lt, -0.40), (1, false, Cmp::Ge, 0.50), (2, false, Cmp::Gt, 0.23), (2, false, Cmp::Lt, 0.33)] },
    Idea { name: "longtermist", family: "Green-tech / governance futures", conds: &[(0, true, Cmp::Lt, 0.45), (1, false, Cmp::Ge, 0.60), (1, false, Cmp::Lt, 0.70), (2, false, Cmp::Ge, 0.60), (2, false, Cmp::Lt, 0.70), (3, false, Cmp::Ge, -0.45), (3, false, Cmp::Lt, -0.35), (4, false, Cmp::Ge, -0.25), (4, false, Cmp::Lt, -0.15)] },
    Idea { name: "effective altruist", family: "Green-tech / governance futures", conds: &[(0, false, Cmp::Gt, 0.30), (1, false, Cmp::Gt, 0.40), (2, false, Cmp::Ge, 0.45), (3, false, Cmp::Lt, 0.20)] },
    Idea { name: "futarchist", family: "Green-tech / governance futures", conds: &[(0, false, Cmp::Ge, 0.75), (0, false, Cmp::Lt, 0.95), (1, false, Cmp::Ge, 0.65), (1, false, Cmp::Lt, 0.98), (2, false, Cmp::Ge, 0.25), (2, false, Cmp::Lt, 0.55), (3, false, Cmp::Ge, -0.55), (3, false, Cmp::Lt, -0.25), (4, false, Cmp::Ge, -0.65), (4, false, Cmp::Lt, 0.35)] },
    Idea { name: "lottocratic / sortitionist", family: "Green-tech / governance futures", conds: &[(0, false, Cmp::Ge, -0.80), (0, false, Cmp::Lt, -0.30), (1, false, Cmp::Ge, 0.75), (1, false, Cmp::Lt, 0.95), (2, false, Cmp::Ge, 0.00), (2, false, Cmp::Lt, 0.62), (3, false, Cmp::Ge, -0.65), (3, false, Cmp::Lt, 0.75), (4, false, Cmp::Ge, -0.45), (4, false, Cmp::Lt, 0.85)] },
    Idea { name: "liquid democracy advocate", family: "Green-tech / governance futures", conds: &[(0, false, Cmp::Ge, -0.80), (0, false, Cmp::Lt, 0.95), (1, false, Cmp::Ge, 0.60), (1, false, Cmp::Lt, 0.98), (2, false, Cmp::Ge, 0.00), (2, false, Cmp::Lt, 0.73), (3, false, Cmp::Ge, -0.65), (3, false, Cmp::Lt, 0.75), (4, false, Cmp::Ge, -0.65), (4, false, Cmp::Lt, 0.85)] },
    Idea { name: "Russian cosmist", family: "Russian cosmism / God-building", conds: &[(0, false, Cmp::Lt, -0.40), (1, false, Cmp::Ge, 0.25), (2, false, Cmp::Gt, 0.45)] },
    Idea { name: "God-builder (bogostroitel)", family: "Russian cosmism / God-building", conds: &[(0, false, Cmp::Lt, -0.40), (1, false, Cmp::Gt, 0.20), (2, false, Cmp::Gt, 0.38), (2, false, Cmp::Lt, 0.70)] },
    Idea { name: "bioconservative", family: "Bioconservatism / anti-enhancement", conds: &[(0, false, Cmp::Ge, -0.85), (0, false, Cmp::Lt, -0.25), (1, false, Cmp::Ge, -1.00), (1, false, Cmp::Lt, -0.15), (2, false, Cmp::Ge, -0.98), (2, false, Cmp::Lt, -0.70), (3, false, Cmp::Ge, -0.45), (3, false, Cmp::Lt, 0.95), (4, false, Cmp::Ge, 0.15), (4, false, Cmp::Lt, 0.95)] },
    Idea { name: "religious bioconservative", family: "Bioconservatism / anti-enhancement", conds: &[(0, false, Cmp::Ge, -0.80), (0, false, Cmp::Lt, -0.70), (1, false, Cmp::Ge, -0.25), (1, false, Cmp::Lt, -0.15), (2, false, Cmp::Ge, -0.98), (2, false, Cmp::Lt, -0.88), (3, false, Cmp::Ge, -0.45), (3, false, Cmp::Lt, -0.35), (4, false, Cmp::Ge, 0.85), (4, false, Cmp::Lt, 0.95)] },
    Idea { name: "left bioconservative", family: "Bioconservatism / anti-enhancement", conds: &[(0, false, Cmp::Lt, -0.40), (1, false, Cmp::Gt, 0.35), (2, false, Cmp::Ge, -0.00), (2, false, Cmp::Lt, 0.10)] },
    Idea { name: "Evolian traditionalist", family: "Traditionalist / authoritarian right", conds: &[(0, false, Cmp::Ge, -0.90), (0, false, Cmp::Lt, -0.65), (1, false, Cmp::Ge, -1.00), (1, false, Cmp::Lt, -0.80), (2, false, Cmp::Ge, -0.93), (2, false, Cmp::Lt, -0.50), (3, false, Cmp::Ge, 0.35), (3, false, Cmp::Lt, 0.95), (4, false, Cmp::Ge, 0.25), (4, false, Cmp::Lt, 0.95)] },
    Idea { name: "Guénonian perennialist", family: "Traditionalist / authoritarian right", conds: &[(0, false, Cmp::Ge, -0.90), (0, false, Cmp::Lt, -0.65), (1, false, Cmp::Ge, -1.00), (1, false, Cmp::Lt, -0.80), (2, false, Cmp::Ge, -0.93), (2, false, Cmp::Lt, -0.50), (3, false, Cmp::Ge, 0.35), (3, false, Cmp::Lt, 0.95), (4, false, Cmp::Ge, 0.25), (4, false, Cmp::Lt, 0.95)] },
    Idea { name: "eco-fascist", family: "Traditionalist / authoritarian right", conds: &[(0, false, Cmp::Ge, -0.85), (0, false, Cmp::Lt, -0.65), (1, false, Cmp::Ge, -1.00), (1, false, Cmp::Lt, -0.85), (2, false, Cmp::Ge, -0.93), (2, false, Cmp::Lt, -0.77), (3, false, Cmp::Ge, 0.45), (3, false, Cmp::Lt, 0.95), (4, false, Cmp::Ge, 0.45), (4, false, Cmp::Lt, 0.75)] },
    Idea { name: "environmental authoritarian", family: "Traditionalist / authoritarian right", conds: &[(0, false, Cmp::Ge, -0.90), (0, false, Cmp::Lt, -0.35), (1, false, Cmp::Ge, -1.00), (1, false, Cmp::Lt, -0.77), (2, false, Cmp::Ge, -0.93), (2, false, Cmp::Lt, -0.50), (3, false, Cmp::Ge, -0.05), (3, false, Cmp::Lt, 0.95), (4, false, Cmp::Ge, 0.05), (4, false, Cmp::Lt, 0.95)] },
    Idea { name: "national-anarchist", family: "Traditionalist / authoritarian right", conds: &[(0, false, Cmp::Lt, -0.10), (1, false, Cmp::Gt, -0.07), (1, false, Cmp::Lt, 0.03), (2, false, Cmp::Lt, -0.70)] },
    Idea { name: "national-bolshevik (Nazbol)", family: "Traditionalist / authoritarian right", conds: &[(0, false, Cmp::Ge, -0.90), (0, false, Cmp::Lt, -0.75), (1, false, Cmp::Ge, -1.00), (1, false, Cmp::Lt, -0.80), (2, false, Cmp::Ge, -0.93), (2, false, Cmp::Lt, -0.25), (3, false, Cmp::Ge, 0.25), (3, false, Cmp::Lt, 0.95), (4, false, Cmp::Ge, 0.25), (4, false, Cmp::Lt, 0.95)] },
    Idea { name: "Eurasianist / Duginist", family: "Traditionalist / authoritarian right", conds: &[(0, false, Cmp::Ge, -0.90), (0, false, Cmp::Lt, -0.75), (1, false, Cmp::Ge, -1.00), (1, false, Cmp::Lt, -0.88), (2, false, Cmp::Ge, -0.93), (2, false, Cmp::Lt, -0.60), (3, false, Cmp::Ge, 0.85), (3, false, Cmp::Lt, 0.95), (4, false, Cmp::Ge, 0.65), (4, false, Cmp::Lt, 0.95)] },
    Idea { name: "Strasserist", family: "Traditionalist / authoritarian right", conds: &[(0, false, Cmp::Ge, -0.90), (0, false, Cmp::Lt, -0.65), (1, false, Cmp::Ge, -1.00), (1, false, Cmp::Lt, -0.80), (2, false, Cmp::Ge, -0.93), (2, false, Cmp::Lt, -0.50), (3, false, Cmp::Ge, 0.35), (3, false, Cmp::Lt, 0.95), (4, false, Cmp::Ge, 0.25), (4, false, Cmp::Lt, 0.95)] },
    Idea { name: "Falangist", family: "Traditionalist / authoritarian right", conds: &[(0, false, Cmp::Ge, -0.90), (0, false, Cmp::Lt, -0.50), (1, false, Cmp::Ge, -1.00), (1, false, Cmp::Lt, -0.85), (2, false, Cmp::Ge, -0.93), (2, false, Cmp::Lt, -0.45), (3, false, Cmp::Ge, -0.35), (3, false, Cmp::Lt, 0.95), (4, false, Cmp::Ge, 0.25), (4, false, Cmp::Lt, 0.95)] },
    Idea { name: "paleoconservative", family: "Traditionalist / authoritarian right", conds: &[(0, false, Cmp::Ge, 0.50), (0, false, Cmp::Lt, 0.70), (1, false, Cmp::Ge, -0.82), (1, false, Cmp::Lt, -0.65), (2, false, Cmp::Ge, -0.45), (2, false, Cmp::Lt, -0.35), (3, false, Cmp::Ge, 0.25), (3, false, Cmp::Lt, 0.75), (4, false, Cmp::Ge, 0.45), (4, false, Cmp::Lt, 0.85)] },
    Idea { name: "MAGA populist", family: "Traditionalist / authoritarian right", conds: &[(0, false, Cmp::Ge, 0.20), (0, false, Cmp::Lt, 1.00), (1, false, Cmp::Ge, -0.95), (1, false, Cmp::Lt, -0.70), (2, false, Cmp::Ge, -0.50), (2, false, Cmp::Lt, -0.33), (3, false, Cmp::Ge, 0.15), (3, false, Cmp::Lt, 0.45), (4, false, Cmp::Ge, 0.05), (4, false, Cmp::Lt, 0.55)] },
    Idea { name: "religious traditionalist", family: "religious", conds: &[(0, false, Cmp::Ge, -0.90), (0, false, Cmp::Lt, 1.00), (1, false, Cmp::Ge, -1.00), (1, false, Cmp::Lt, -0.63), (2, false, Cmp::Ge, -0.93), (2, false, Cmp::Lt, -0.28), (3, false, Cmp::Ge, -0.65), (3, false, Cmp::Lt, 1.00), (4, false, Cmp::Ge, -0.25), (4, false, Cmp::Lt, 0.95)] },
    Idea { name: "race realist / HBD-aware", family: "Traditionalist / authoritarian right", conds: &[(0, false, Cmp::Ge, -0.90), (0, false, Cmp::Lt, 1.00), (1, false, Cmp::Ge, -1.00), (1, false, Cmp::Lt, -0.57), (2, false, Cmp::Ge, -0.93), (2, false, Cmp::Lt, -0.28), (3, false, Cmp::Ge, -0.65), (3, false, Cmp::Lt, 1.00), (4, false, Cmp::Ge, -0.25), (4, false, Cmp::Lt, 0.95)] },
    Idea { name: "conservative anti-woke", family: "Traditionalist / authoritarian right", conds: &[(0, false, Cmp::Ge, 0.20), (0, false, Cmp::Lt, 1.00), (1, false, Cmp::Ge, -0.95), (1, false, Cmp::Lt, -0.65), (2, false, Cmp::Ge, -0.50), (2, false, Cmp::Lt, -0.33), (3, false, Cmp::Ge, 0.15), (3, false, Cmp::Lt, 0.75), (4, false, Cmp::Ge, 0.05), (4, false, Cmp::Lt, 0.85)] },
    Idea { name: "identitarian", family: "Traditionalist / authoritarian right", conds: &[(0, false, Cmp::Ge, -0.90), (0, false, Cmp::Lt, 1.00), (1, false, Cmp::Ge, -1.00), (1, false, Cmp::Lt, -0.57), (2, false, Cmp::Ge, -0.93), (2, false, Cmp::Lt, -0.28), (3, false, Cmp::Ge, -0.65), (3, false, Cmp::Lt, 1.00), (4, false, Cmp::Ge, -0.25), (4, false, Cmp::Lt, 0.95)] },
    Idea { name: "ethno-pluralist", family: "Traditionalist / authoritarian right", conds: &[(0, true, Cmp::Lt, 0.45), (1, false, Cmp::Ge, -1.00), (1, false, Cmp::Lt, -0.63), (2, false, Cmp::Ge, -0.87), (2, false, Cmp::Lt, -0.28), (3, false, Cmp::Ge, -0.65), (3, false, Cmp::Lt, 1.00), (4, false, Cmp::Ge, -0.25), (4, false, Cmp::Lt, 0.65)] },
    Idea { name: "authoritarian state capitalist", family: "Traditionalist / authoritarian right", conds: &[(0, false, Cmp::Ge, -0.55), (0, false, Cmp::Lt, 0.05), (1, false, Cmp::Ge, -1.00), (1, false, Cmp::Lt, -0.85), (2, false, Cmp::Ge, -0.62), (2, false, Cmp::Lt, -0.20), (3, false, Cmp::Ge, -0.25), (3, false, Cmp::Lt, 0.85), (4, false, Cmp::Ge, 0.35), (4, false, Cmp::Lt, 0.75)] },
    Idea { name: "Marxist-Leninist (vanguardist)", family: "Marxist-Leninist / 20th-century left", conds: &[(0, false, Cmp::Ge, -1.00), (0, false, Cmp::Lt, -0.85), (1, false, Cmp::Ge, -1.00), (1, false, Cmp::Lt, -0.90), (2, false, Cmp::Ge, 0.00), (2, false, Cmp::Lt, 0.20), (3, false, Cmp::Ge, -0.25), (3, false, Cmp::Lt, -0.15), (4, false, Cmp::Ge, 0.95), (4, false, Cmp::Le, 1.00)] },
    Idea { name: "Trotskyist", family: "Marxist-Leninist / 20th-century left", conds: &[(0, false, Cmp::Lt, -0.85), (1, false, Cmp::Lt, -0.60), (2, false, Cmp::Ge, 0.50), (4, false, Cmp::Gt, 0.45)] },
    Idea { name: "Maoist", family: "Marxist-Leninist / 20th-century left", conds: &[(0, false, Cmp::Ge, -1.00), (0, false, Cmp::Lt, -0.90), (1, false, Cmp::Ge, -1.00), (1, false, Cmp::Lt, -0.94), (2, false, Cmp::Ge, 0.00), (2, false, Cmp::Lt, 0.10), (3, false, Cmp::Ge, -0.25), (3, false, Cmp::Lt, -0.15), (4, false, Cmp::Ge, 0.95), (4, false, Cmp::Le, 1.00)] },
    Idea { name: "Hoxhaist", family: "Marxist-Leninist / 20th-century left", conds: &[(0, false, Cmp::Ge, -1.00), (0, false, Cmp::Lt, -0.90), (1, false, Cmp::Ge, -1.00), (1, false, Cmp::Lt, -0.94), (2, false, Cmp::Ge, 0.00), (2, false, Cmp::Lt, 0.10), (3, false, Cmp::Ge, -0.25), (3, false, Cmp::Lt, -0.15), (4, false, Cmp::Ge, 0.95), (4, false, Cmp::Le, 1.00)] },
    Idea { name: "Juche", family: "Marxist-Leninist / 20th-century left", conds: &[(0, false, Cmp::Ge, -0.90), (0, false, Cmp::Lt, -0.75), (1, false, Cmp::Ge, -1.00), (1, false, Cmp::Lt, -0.88), (2, false, Cmp::Ge, -0.93), (2, false, Cmp::Lt, -0.60), (3, false, Cmp::Ge, 0.85), (3, false, Cmp::Lt, 0.95), (4, false, Cmp::Ge, 0.65), (4, false, Cmp::Lt, 0.95)] },
    Idea { name: "Ba'athist", family: "Marxist-Leninist / 20th-century left", conds: &[(0, false, Cmp::Gt, -0.80), (0, false, Cmp::Lt, -0.50), (1, false, Cmp::Lt, -0.78), (2, false, Cmp::Gt, -0.10), (2, false, Cmp::Lt, 0.35)] },
    Idea { name: "Chavista / Bolivarian", family: "Marxist-Leninist / 20th-century left", conds: &[(0, false, Cmp::Lt, -0.60), (1, false, Cmp::Gt, -0.27), (1, false, Cmp::Lt, -0.17), (2, false, Cmp::Gt, 0.20)] },
    Idea { name: "Peronist", family: "Marxist-Leninist / 20th-century left", conds: &[(0, false, Cmp::Lt, -0.40), (1, false, Cmp::Gt, -0.28), (1, false, Cmp::Le, -0.17), (2, false, Cmp::Gt, -0.15), (2, false, Cmp::Lt, 0.35)] },
    Idea { name: "Dengist / reform-communist", family: "Marxist-Leninist / 20th-century left", conds: &[(0, false, Cmp::Gt, -0.10), (0, false, Cmp::Lt, 0.40), (1, false, Cmp::Lt, -0.55), (2, false, Cmp::Lt, 0.10), (4, false, Cmp::Lt, -0.20)] },
    Idea { name: "social democrat", family: "Marxist-Leninist / 20th-century left", conds: &[(0, false, Cmp::Ge, -0.40), (0, false, Cmp::Lt, -0.30), (1, false, Cmp::Ge, 0.75), (1, false, Cmp::Lt, 0.85), (2, false, Cmp::Ge, 0.52), (2, false, Cmp::Lt, 0.62), (3, false, Cmp::Ge, -0.65), (3, false, Cmp::Lt, -0.55), (4, false, Cmp::Ge, -0.45), (4, false, Cmp::Lt, -0.35)] },
    Idea { name: "reformist liberal", family: "Marxist-Leninist / 20th-century left", conds: &[(0, false, Cmp::Ge, 0.85), (0, false, Cmp::Lt, 0.95), (1, false, Cmp::Ge, 0.88), (1, false, Cmp::Lt, 0.98), (2, false, Cmp::Ge, 0.40), (2, false, Cmp::Lt, 0.50), (3, false, Cmp::Ge, -0.55), (3, false, Cmp::Lt, -0.45), (4, false, Cmp::Ge, -0.65), (4, false, Cmp::Lt, -0.55)] },
    // ── Internet-native subcultures the five axes can barely see ──────────
    Idea { name: "patsoc / internet tankie", family: "Marxist-Leninist / 20th-century left", conds: &[(0, false, Cmp::Ge, -0.95), (0, false, Cmp::Lt, -0.80), (1, false, Cmp::Ge, -0.87), (1, false, Cmp::Lt, -0.67), (2, false, Cmp::Ge, 0.05), (2, false, Cmp::Lt, 0.27), (3, false, Cmp::Ge, 0.15), (3, false, Cmp::Lt, 0.35), (4, false, Cmp::Ge, 0.65), (4, false, Cmp::Lt, 0.85)] },
    Idea { name: "trad-futurist", family: "Accelerationism / futures", conds: &[(0, false, Cmp::Ge, 0.15), (0, false, Cmp::Lt, 0.25), (1, false, Cmp::Ge, -0.55), (1, false, Cmp::Lt, -0.45), (2, false, Cmp::Ge, 0.00), (2, false, Cmp::Lt, 0.10), (3, false, Cmp::Ge, 0.75), (3, false, Cmp::Lt, 0.85), (4, false, Cmp::Ge, 0.35), (4, false, Cmp::Lt, 0.45)] },
    Idea { name: "anti-modern vitalist", family: "Pagan / vitalist", conds: &[(0, false, Cmp::Ge, -0.90), (0, false, Cmp::Lt, -0.55), (1, false, Cmp::Ge, -1.00), (1, false, Cmp::Lt, -0.80), (2, false, Cmp::Ge, -0.93), (2, false, Cmp::Lt, -0.60), (3, false, Cmp::Ge, 0.45), (3, false, Cmp::Lt, 0.95), (4, false, Cmp::Ge, 0.25), (4, false, Cmp::Lt, 0.95)] },
    Idea { name: "integralist (theocratic)", family: "Integralist", conds: &[(0, false, Cmp::Ge, -0.85), (0, false, Cmp::Lt, 0.30), (1, false, Cmp::Ge, -0.95), (1, false, Cmp::Lt, -0.75), (2, false, Cmp::Ge, -0.87), (2, false, Cmp::Lt, -0.40), (3, false, Cmp::Ge, 0.15), (3, false, Cmp::Lt, 0.75), (4, false, Cmp::Ge, 0.05), (4, false, Cmp::Lt, 0.35)] },
    Idea { name: "conspiracy populist", family: "Crank / conspiracy", conds: &[(0, false, Cmp::Ge, -0.90), (0, false, Cmp::Lt, -0.15), (1, false, Cmp::Ge, -1.00), (1, false, Cmp::Lt, -0.55), (2, false, Cmp::Ge, -0.93), (2, false, Cmp::Lt, -0.40), (3, false, Cmp::Ge, 0.85), (3, false, Cmp::Lt, 1.00), (4, false, Cmp::Ge, 0.45), (4, false, Cmp::Lt, 0.95)] },
    Idea { name: "eschatological crank", family: "Crank / conspiracy", conds: &[(0, false, Cmp::Ge, -0.55), (0, false, Cmp::Lt, -0.45), (1, false, Cmp::Ge, -0.08), (1, false, Cmp::Lt, 0.02), (2, false, Cmp::Ge, -0.10), (2, false, Cmp::Lt, 0.00), (3, false, Cmp::Ge, 0.95), (3, false, Cmp::Le, 1.00), (4, false, Cmp::Ge, 0.85), (4, false, Cmp::Lt, 0.95)] },
];

impl Idea {
    /// Log of the share of the profile space this idea's box covers. Lower means
    /// more specific: `Trotskyist` is a narrower claim than `Marxist-Leninist`.
    /// Feeds `rank` as a discount on depth, never as the primary key.
    /// Ranking by specificity first was tried and reverted: it let a *tight* box
    /// that happens to contain the vector beat a box the vector sits deeply in,
    /// so e.g. Evola came out as `Juche`.
    pub fn log_specificity(&self) -> f64 {
        self.conds
            .iter()
            .map(|&(_, absolute, comparison, threshold)| {
                let t = threshold;
                let fraction = match (absolute, comparison) {
                    (false, Cmp::Lt | Cmp::Le) => (1.0 + t) / 2.0,
                    (false, Cmp::Gt | Cmp::Ge) => (1.0 - t) / 2.0,
                    (true, Cmp::Lt | Cmp::Le) => t,
                    (true, Cmp::Gt | Cmp::Ge) => 1.0 - t,
                };
                if fraction <= 0.0 {
                    f64::NEG_INFINITY
                } else {
                    fraction.ln()
                }
            })
            .sum()
    }

    /// How comfortably the vector clears every threshold of this idea.
    /// Negative means at least one condition fails; zero means it matches only
    /// on a strictly inclusive boundary.
    pub fn margin(&self, vector: &[f64; Axis::ALL.len()]) -> f64 {
        self.conds
            .iter()
            .map(|&(axis, absolute, comparison, threshold)| {
                let value = vector[axis];
                let value = if absolute { value.abs() } else { value };
                match comparison {
                    Cmp::Lt => threshold - value - EPSILON,
                    Cmp::Le => threshold - value,
                    Cmp::Gt => value - threshold - EPSILON,
                    Cmp::Ge => value - threshold,
                }
            })
            .fold(f64::INFINITY, f64::min)
    }
}

/// How much a label's breadth costs it when ranking.
const BREADTH_PENALTY: f64 = 0.02;

/// Best matches for a vector: one idea per family, ranked by how deeply the
/// vector sits inside each box, discounted by the box's breadth.
///
/// Plain depth is not enough once the axis count drops: with five axes the
/// boxes overlap heavily, so a broad label swallows profiles that sit near
/// the centre of a label meant for them.
/// Subtracting `BREADTH_PENALTY * log_volume` makes a tight box that
/// contains the vector beat a roomy one it merely passes through.
pub fn rank(vector: &[f64; Axis::ALL.len()]) -> Vec<(&'static Idea, f64)> {
    let mut scored: Vec<(&'static Idea, f64, f64, f64)> = IDEAS
        .iter()
        .map(|idea| {
            let margin = idea.margin(vector);
            let specificity = idea.log_specificity();
            (idea, margin, specificity, margin - BREADTH_PENALTY * specificity)
        })
        .filter(|(_, margin, _, _)| *margin >= 0.0)
        .collect();
    // Highest score first; ties go to the tighter box, then to name for
    // determinism.
    scored.sort_by(|a, b| {
        b.3.partial_cmp(&a.3)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| a.2.partial_cmp(&b.2).unwrap_or(std::cmp::Ordering::Equal))
            .then_with(|| a.0.name.cmp(b.0.name))
    });

    let mut seen: Vec<&'static str> = Vec::new();
    let mut picked = Vec::new();
    for (idea, margin, _, _) in scored {
        if seen.contains(&idea.family) {
            continue;
        }
        seen.push(idea.family);
        picked.push((idea, margin));
        if picked.len() == MAX_MATCHES {
            break;
        }
    }
    picked
}

pub const MAX_MATCHES: usize = 5;

pub fn assess(vector: &[f64; Axis::ALL.len()]) -> Vec<(&'static str, f64)> {
    rank(vector)
        .into_iter()
        .map(|(idea, margin)| (idea.name, margin))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::{assess, IDEAS};
    use crate::axis::Axis;

    #[test]
    fn table_is_well_formed() {
        assert!(IDEAS.len() > 80);
        for idea in IDEAS {
            assert!(!idea.conds.is_empty(), "{} has no conditions", idea.name);
            for &(axis, _, _, threshold) in idea.conds {
                assert!(axis < Axis::ALL.len(), "{} uses axis {}", idea.name, axis);
                assert!(
                    (-1.0..=1.0).contains(&threshold),
                    "{} has an out-of-range threshold {threshold}",
                    idea.name
                );
            }
        }
    }

    #[test]
    fn a_neutral_profile_matches_nothing() {
        assert!(assess(&[0.0; Axis::ALL.len()]).is_empty());
    }

    #[test]
    fn specificity_orders_narrow_labels_first() {
        let spec = |name: &str| {
            IDEAS
                .iter()
                .find(|idea| idea.name == name)
                .expect("label exists")
                .log_specificity()
        };
        assert!(
            spec("Hoxhaist") < spec("Marxist-Leninist (vanguardist)"),
            "a narrower box must come first among equally deep matches"
        );
    }
}
