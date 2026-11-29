//! Reference figure vectors for similarity matching.
//!
//! The roster is curated rather than encyclopaedic: 65 figures in 11 clusters,
//! weighted toward internet-native scenes (neoreaction, alt-right, alt-trad,
//! post-right, post-left, internet tankies, accel, cypherpunk, rationalist,
//! crank / conspiracy and the RU segment) plus a few canonical anchors
//! (Rand, Chomsky, Lenin, Mao, Evola, Dugin, Kaczynski) that the lower-internet
//! labels otherwise float free from.
//!
//! Every vector is hand-assigned in scripts/gen_figures.py, which regenerates
//! this file: edit the table there, not the FIGURES array here.

use crate::axis::Axis;

#[derive(Clone, Copy, Debug)]
pub struct Figure {
    pub name: &'static str,
    pub vector: [f64; Axis::ALL.len()],
}

const fn profile(
    name: &'static str,
    market: f64,
    autonomy: f64,
    progress: f64,
    obscurity: f64,
    revolutionism: f64,
) -> Figure {
    let mut vector = [0.0; Axis::ALL.len()];
    vector[Axis::Market.index()] = market;
    vector[Axis::Autonomy.index()] = autonomy;
    vector[Axis::Progress.index()] = progress;
    vector[Axis::Obscurity.index()] = obscurity;
    vector[Axis::Revolutionism.index()] = revolutionism;
    Figure { name, vector }
}


pub const FIGURES: &[Figure] = &[
    // ── Neoreaction / Dark Enlightenment ──────────────────────────────────
    profile(
        "Curtis Yarvin (Mencius Moldbug)",
        0.65,
        -0.7,
        -0.4,
        0.7,
        0.8,
    ),
    profile(
        "Nick Land",
        0.9,
        -0.33,
        0.25,
        0.9,
        0.75,
    ),
    profile(
        "Hans-Hermann Hoppe",
        0.95,
        -0.75,
        -0.38,
        0.2,
        0.3,
    ),
    profile(
        "Michael Anissimov",
        0.45,
        -0.33,
        -0.25,
        0.2,
        0.1,
    ),
    profile(
        "Spandrell",
        0.25,
        -0.9,
        -0.45,
        0.4,
        0.1,
    ),
    profile(
        "Steve Sailer",
        0.2,
        -0.72,
        -0.48,
        -0.6,
        -0.2,
    ),
    profile(
        "Vox Day (Theodore Beale)",
        0.55,
        -0.77,
        -0.4,
        0.3,
        0.5,
    ),
    // ── Alt-right / internet-native right ─────────────────────────────────
    profile(
        "Jack Donovan",
        -0.15,
        -0.7,
        -0.45,
        0.1,
        0.1,
    ),
    profile(
        "Michael Malice",
        0.3,
        0.65,
        0.12,
        -0.4,
        0.2,
    ),
    profile(
        "Kantbot",
        0.1,
        -0.75,
        -0.33,
        0.6,
        0.1,
    ),
    profile(
        "Bronze Age Pervert (Costin Alamariu)",
        0.0,
        -0.93,
        -0.55,
        0.8,
        0.4,
    ),
    profile(
        "Nick Fuentes",
        -0.6,
        -0.9,
        -0.53,
        -0.3,
        0.3,
    ),
    profile(
        "Andrew Anglin",
        -0.55,
        -0.9,
        -0.55,
        0.2,
        0.5,
    ),
    profile(
        "Millennial Woes",
        -0.5,
        -0.85,
        -0.5,
        0.4,
        0.2,
    ),
    // ── Alt-internet traditionalist / vitalist ────────────────────────────
    profile(
        "Raw Egg Nationalist",
        -0.35,
        -0.68,
        -0.75,
        0.1,
        0.2,
    ),
    profile(
        "Zero HP Lovecraft",
        -0.25,
        -0.7,
        -0.68,
        0.5,
        0.2,
    ),
    profile(
        "The Golden One",
        -0.3,
        -0.8,
        -0.82,
        0.2,
        0.2,
    ),
    profile(
        "Varg Vikernes",
        -0.7,
        -0.9,
        -0.82,
        0.5,
        0.5,
    ),
    profile(
        "Jay Dyer",
        -0.8,
        -0.85,
        -0.55,
        0.7,
        0.3,
    ),
    profile(
        "Owen Benjamin",
        -0.6,
        -0.85,
        -0.72,
        0.6,
        0.3,
    ),
    profile(
        "E. Michael Jones",
        -0.6,
        -0.82,
        -0.62,
        0.4,
        0.1,
    ),
    // ── Post-right / identitarian / traditionalist ────────────────────────
    profile(
        "Guillaume Faye",
        -0.5,
        -0.82,
        -0.38,
        0.4,
        0.8,
    ),
    profile(
        "Alain de Benoist",
        -0.6,
        -0.62,
        -0.47,
        0.6,
        0.4,
    ),
    profile(
        "Jason Jorjani",
        0.2,
        -0.5,
        0.05,
        0.8,
        0.4,
    ),
    profile(
        "Julius Evola",
        -0.8,
        -0.95,
        -0.88,
        0.9,
        0.7,
    ),
    profile(
        "Alexander Dugin",
        -0.85,
        -0.93,
        -0.65,
        0.9,
        0.9,
    ),
    profile(
        "Jonathan Bowden",
        -0.55,
        -0.8,
        -0.4,
        0.6,
        0.6,
    ),
    // ── Left / post-left internet ─────────────────────────────────────────
    profile(
        "Vaush (Ian Kochinski)",
        -0.35,
        0.8,
        0.57,
        -0.6,
        -0.4,
    ),
    profile(
        "Hasan Piker",
        -0.7,
        0.65,
        0.53,
        -0.5,
        -0.2,
    ),
    profile(
        "Noam Chomsky",
        -0.75,
        0.9,
        0.5,
        -0.2,
        0.1,
    ),
    profile(
        "Hakim Bey",
        -0.6,
        0.9,
        0.05,
        0.7,
        0.8,
    ),
    profile(
        "Bob Black",
        -0.7,
        0.85,
        -0.1,
        -0.2,
        0.7,
    ),
    profile(
        "John Zerzan",
        -0.85,
        0.65,
        -0.53,
        -0.2,
        0.9,
    ),
    profile(
        "Ted Kaczynski",
        -0.75,
        -0.2,
        -0.93,
        -0.4,
        0.9,
    ),
    profile(
        "Felix Biederman (Chapo Trap House)",
        -0.6,
        0.72,
        0.47,
        0.3,
        0.3,
    ),
    profile(
        "Dasha Nekrasova (Red Scare)",
        -0.5,
        0.72,
        0.2,
        0.5,
        0.4,
    ),
    profile(
        "Natalie Wynn (ContraPoints)",
        -0.4,
        0.75,
        0.68,
        0.3,
        -0.2,
    ),
    profile(
        "Mark Fisher (k-punk)",
        -0.65,
        0.75,
        0.47,
        0.2,
        0.2,
    ),
    // ── Internet tankies ──────────────────────────────────────────────────
    profile(
        "Jackson Hinkle",
        -0.85,
        -0.82,
        0.1,
        0.3,
        0.7,
    ),
    profile(
        "FinnishBolshevik",
        -0.9,
        -0.72,
        0.22,
        0.2,
        0.8,
    ),
    profile(
        "Vladimir Lenin",
        -0.9,
        -0.95,
        0.15,
        -0.2,
        1.0,
    ),
    profile(
        "Mao Zedong",
        -0.95,
        -0.99,
        0.05,
        -0.2,
        1.0,
    ),
    // ── Accelerationism / posthumanism ────────────────────────────────────
    profile(
        "Reza Negarestani",
        -0.1,
        0.28,
        0.65,
        0.9,
        0.1,
    ),
    profile(
        "Ray Brassier",
        -0.1,
        0.3,
        0.45,
        0.7,
        0.1,
    ),
    profile(
        "Ubermarginal",
        -0.45,
        0.6,
        0.4,
        0.85,
        0.45,
    ),
    // ── Crypto / cypherpunk / techno-libertarian ──────────────────────────
    profile(
        "Satoshi Nakamoto",
        0.85,
        0.7,
        0.3,
        -0.4,
        0.2,
    ),
    profile(
        "Cody Wilson",
        0.9,
        0.62,
        0.1,
        -0.2,
        0.6,
    ),
    profile(
        "Timothy C. May",
        0.8,
        0.77,
        0.5,
        -0.3,
        0.3,
    ),
    profile(
        "Peter Thiel",
        0.9,
        0.1,
        0.2,
        -0.2,
        -0.1,
    ),
    profile(
        "Ayn Rand",
        0.95,
        0.53,
        -0.03,
        -0.6,
        -0.4,
    ),
    // ── Rationalist internet ──────────────────────────────────────────────
    profile(
        "Eliezer Yudkowsky",
        -0.1,
        0.1,
        0.8,
        0.4,
        0.0,
    ),
    profile(
        "Scott Alexander",
        0.1,
        0.65,
        0.65,
        -0.4,
        -0.2,
    ),
    profile(
        "Gwern Branwen",
        0.2,
        0.25,
        0.6,
        0.6,
        0.0,
    ),
    // ── Conspiracy / raw schizo ───────────────────────────────────────────
    profile(
        "Terry A. Davis",
        -0.5,
        -0.03,
        -0.05,
        1.0,
        0.9,
    ),
    profile(
        "Alex Jones",
        -0.2,
        -0.6,
        -0.5,
        0.9,
        0.5,
    ),
    profile(
        "Q (anonymous)",
        -0.3,
        -0.9,
        -0.45,
        0.95,
        0.6,
    ),
    // ── Russian / CIS internet ────────────────────────────────────────────
    profile(
        "Mikhail Khazin",
        -0.7,
        -0.85,
        -0.55,
        0.4,
        0.4,
    ),
    profile(
        "Igor Strelkov",
        -0.6,
        -0.95,
        -0.5,
        0.2,
        0.9,
    ),
    profile(
        "Egor Prosvirnin",
        -0.3,
        -0.9,
        -0.45,
        0.2,
        0.5,
    ),
    profile(
        "Maxim Martsinkevich (Tesak)",
        -0.4,
        -0.97,
        -0.57,
        0.0,
        0.6,
    ),
    profile(
        "Artemy Lebedev",
        0.3,
        0.3,
        0.25,
        0.3,
        0.1,
    ),
    profile(
        "Mikhail Svetov",
        0.9,
        0.93,
        0.45,
        -0.5,
        -0.6,
    ),
    profile(
        "Yevgeny Prigozhin",
        -0.5,
        -0.9,
        -0.25,
        -0.2,
        0.7,
    ),
    profile(
        "Eduard Limonov",
        -0.8,
        -0.85,
        -0.3,
        0.3,
        0.8,
    ),
    profile(
        "Nestor Makhno",
        -0.85,
        0.8,
        0.05,
        -0.2,
        1.0,
    ),
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lookup_table_is_non_empty() {
        assert!(!FIGURES.is_empty());
    }

    #[test]
    fn all_vectors_are_within_unit_interval() {
        for figure in FIGURES {
            for &value in &figure.vector {
                assert!(
                    (-1.0..=1.0).contains(&value),
                    "{} has out‑of‑range value {}",
                    figure.name,
                    value
                );
            }
        }
    }
}
