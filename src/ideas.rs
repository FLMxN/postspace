//! Ideology matching.
//!
//! The table is declarative: an idea matches when all of its conditions
//! hold, each one a comparison against an axis value (or its absolute
//! value, for axes where the direction does not matter).
//!
//! Each label names one or more reference figures, and its box is the
//! bounding box of those figures plus a small pad. That keeps labels anchored
//! to the roster rather than to thresholds fitted for an older seven-axis
//! table, and it guarantees that every reference figure matches at least its
//! own label. `scripts/gen_ideas.py` regenerates the table; edit the roster
//! and the membership list there, not the thresholds here.
//!
//! Labels are grouped into families, and `rank` returns at most one label per
//! family: the taxonomy is coarse enough that two labels from one family add
//! no information. `closest` returns the nearest boxes instead, so a profile
//! that clears nothing still gets three labels to think about.
//!
//! `scripts/convert_ideas.py` mirrors the table into `src/rust-data.js`
//! so the web build and the CLI cannot drift apart.

use crate::axis::Axis;

const EPSILON: f64 = 1e-9;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Cmp {
    Lt,
    Le,
    #[allow(dead_code)]
    Gt,
    Ge,
}

pub type Cond = (usize, bool, Cmp, f64);

pub struct Idea {
    pub name: &'static str,
    #[allow(dead_code)] // web label
    pub name_ru: &'static str,
    pub family: &'static str,
    pub conds: &'static [Cond],
}

pub const IDEAS: &[Idea] = &[
    Idea { name: "verticalist (siloviki state)", name_ru: "вертикалист (силовое государство)", family: "Russian power", conds: &[(0, false, Cmp::Ge, -0.55), (0, false, Cmp::Lt, -0.10), (1, false, Cmp::Ge, -1.00), (1, false, Cmp::Lt, -0.70), (2, false, Cmp::Ge, -0.25), (2, false, Cmp::Lt, 0.00), (3, false, Cmp::Ge, -0.05), (3, false, Cmp::Lt, 0.20), (4, false, Cmp::Ge, 0.65), (4, false, Cmp::Le, 1.00)] },
    Idea { name: "sovereign postmodernist", name_ru: "суверенный постмодернист", family: "Russian power", conds: &[(0, false, Cmp::Ge, -0.65), (0, false, Cmp::Lt, -0.45), (1, false, Cmp::Ge, -0.85), (1, false, Cmp::Lt, -0.65), (2, false, Cmp::Ge, 0.05), (2, false, Cmp::Lt, 0.25), (3, false, Cmp::Ge, 0.60), (3, false, Cmp::Lt, 0.80), (4, false, Cmp::Ge, 0.60), (4, false, Cmp::Lt, 0.80)] },
    Idea { name: "nuclear realist", name_ru: "ядерный реалист", family: "Russian power", conds: &[(0, false, Cmp::Ge, -0.40), (0, false, Cmp::Lt, -0.20), (1, false, Cmp::Ge, -0.65), (1, false, Cmp::Lt, -0.45), (2, false, Cmp::Ge, -0.10), (2, false, Cmp::Lt, 0.10), (3, false, Cmp::Ge, 0.15), (3, false, Cmp::Lt, 0.35), (4, false, Cmp::Ge, 0.90), (4, false, Cmp::Le, 1.00)] },
    Idea { name: "state TV propagandist", name_ru: "государственный пропагандист", family: "Russian power", conds: &[(0, false, Cmp::Ge, -0.50), (0, false, Cmp::Lt, -0.30), (1, false, Cmp::Ge, -1.00), (1, false, Cmp::Lt, -0.85), (2, false, Cmp::Ge, -0.40), (2, false, Cmp::Lt, -0.20), (3, false, Cmp::Ge, 0.35), (3, false, Cmp::Lt, 0.55), (4, false, Cmp::Ge, 0.85), (4, false, Cmp::Le, 1.00)] },
    Idea { name: "Russian imperialist", name_ru: "русский имперец", family: "Russian imperial right", conds: &[(0, false, Cmp::Ge, -0.95), (0, false, Cmp::Lt, -0.75), (1, false, Cmp::Ge, -1.00), (1, false, Cmp::Lt, -0.80), (2, false, Cmp::Ge, -0.55), (2, false, Cmp::Lt, -0.35), (3, false, Cmp::Ge, 0.65), (3, false, Cmp::Lt, 0.85), (4, false, Cmp::Ge, 0.80), (4, false, Cmp::Le, 1.00)] },
    Idea { name: "Orthodox imperialist", name_ru: "православный империалист", family: "Russian imperial right", conds: &[(0, false, Cmp::Ge, -0.50), (0, false, Cmp::Lt, -0.05), (1, false, Cmp::Ge, -0.95), (1, false, Cmp::Lt, -0.70), (2, false, Cmp::Ge, -0.80), (2, false, Cmp::Lt, -0.50), (3, false, Cmp::Ge, 0.40), (3, false, Cmp::Lt, 0.70), (4, false, Cmp::Ge, 0.60), (4, false, Cmp::Lt, 0.95)] },
    Idea { name: "irredentist militant", name_ru: "ирредентист-милитарист", family: "Russian imperial right", conds: &[(0, false, Cmp::Ge, -0.70), (0, false, Cmp::Lt, -0.50), (1, false, Cmp::Ge, -1.00), (1, false, Cmp::Lt, -0.85), (2, false, Cmp::Ge, -0.55), (2, false, Cmp::Lt, -0.35), (3, false, Cmp::Ge, 0.00), (3, false, Cmp::Lt, 0.20), (4, false, Cmp::Ge, 0.90), (4, false, Cmp::Le, 1.00)] },
    Idea { name: "national-bolshevik (Nazbol)", name_ru: "национал-большевик (нацбол)", family: "Russian imperial right", conds: &[(0, false, Cmp::Ge, -0.90), (0, false, Cmp::Lt, -0.60), (1, false, Cmp::Ge, -0.95), (1, false, Cmp::Lt, -0.45), (2, false, Cmp::Ge, -0.40), (2, false, Cmp::Lt, -0.20), (3, false, Cmp::Ge, 0.35), (3, false, Cmp::Lt, 0.65), (4, false, Cmp::Ge, 0.65), (4, false, Cmp::Lt, 0.90)] },
    Idea { name: "Eurasianist / Duginist", name_ru: "евразиец / дугинист", family: "Russian imperial right", conds: &[(0, false, Cmp::Ge, -0.95), (0, false, Cmp::Lt, -0.75), (1, false, Cmp::Ge, -1.00), (1, false, Cmp::Lt, -0.85), (2, false, Cmp::Ge, -0.75), (2, false, Cmp::Lt, -0.55), (3, false, Cmp::Ge, 0.80), (3, false, Cmp::Le, 1.00), (4, false, Cmp::Ge, 0.80), (4, false, Cmp::Le, 1.00)] },
    Idea { name: "street ultra / vigilante", name_ru: "уличный ультрас", family: "Russian street ultra", conds: &[(0, false, Cmp::Ge, -0.55), (0, false, Cmp::Lt, -0.20), (1, false, Cmp::Ge, -1.00), (1, false, Cmp::Lt, -0.70), (2, false, Cmp::Ge, -0.65), (2, false, Cmp::Lt, -0.30), (3, false, Cmp::Ge, -0.25), (3, false, Cmp::Lt, 0.40), (4, false, Cmp::Ge, 0.50), (4, false, Cmp::Lt, 0.70)] },
    Idea { name: "technocrat-manager", name_ru: "технократ-менеджер", family: "Russian technocracy", conds: &[(0, false, Cmp::Ge, 0.60), (0, false, Cmp::Lt, 0.80), (1, false, Cmp::Ge, -0.35), (1, false, Cmp::Lt, -0.15), (2, false, Cmp::Ge, 0.45), (2, false, Cmp::Lt, 0.65), (3, false, Cmp::Ge, -0.20), (3, false, Cmp::Lt, 0.00), (4, false, Cmp::Ge, -0.10), (4, false, Cmp::Lt, 0.10)] },
    Idea { name: "fiscal liberal", name_ru: "фискальный либерал", family: "Russian technocracy", conds: &[(0, false, Cmp::Ge, 0.70), (0, false, Cmp::Lt, 0.90), (1, false, Cmp::Ge, 0.15), (1, false, Cmp::Lt, 0.35), (2, false, Cmp::Ge, 0.25), (2, false, Cmp::Lt, 0.45), (3, false, Cmp::Ge, -0.45), (3, false, Cmp::Lt, -0.25), (4, false, Cmp::Ge, -0.40), (4, false, Cmp::Lt, -0.20)] },
    Idea { name: "warlord oligarch", name_ru: "военный олигарх", family: "Russian technocracy", conds: &[(0, false, Cmp::Ge, -0.50), (0, false, Cmp::Lt, -0.30), (1, false, Cmp::Ge, -1.00), (1, false, Cmp::Lt, -0.80), (2, false, Cmp::Ge, -0.20), (2, false, Cmp::Lt, 0.00), (3, false, Cmp::Ge, -0.30), (3, false, Cmp::Lt, -0.10), (4, false, Cmp::Ge, 0.80), (4, false, Cmp::Le, 1.00)] },
    Idea { name: "anti-war entrepreneur", name_ru: "антивоенный предприниматель", family: "Russian business / IT", conds: &[(0, false, Cmp::Ge, 0.85), (0, false, Cmp::Le, 1.00), (1, false, Cmp::Ge, 0.25), (1, false, Cmp::Lt, 0.45), (2, false, Cmp::Ge, 0.20), (2, false, Cmp::Lt, 0.40), (3, false, Cmp::Ge, -0.60), (3, false, Cmp::Lt, -0.40), (4, false, Cmp::Ge, -0.75), (4, false, Cmp::Lt, -0.55)] },
    Idea { name: "tech emigrant", name_ru: "техно-эмигрант", family: "Russian business / IT", conds: &[(0, false, Cmp::Ge, 0.65), (0, false, Cmp::Lt, 0.90), (1, false, Cmp::Ge, 0.25), (1, false, Cmp::Le, 1.00), (2, false, Cmp::Ge, 0.40), (2, false, Cmp::Lt, 0.80), (3, false, Cmp::Ge, 0.05), (3, false, Cmp::Lt, 0.35), (4, false, Cmp::Ge, -0.65), (4, false, Cmp::Lt, -0.40)] },
    Idea { name: "opposition oligarch", name_ru: "олигарх-оппозиционер", family: "Russian business / IT", conds: &[(0, false, Cmp::Ge, 0.75), (0, false, Cmp::Lt, 0.95), (1, false, Cmp::Ge, 0.45), (1, false, Cmp::Lt, 0.65), (2, false, Cmp::Ge, 0.20), (2, false, Cmp::Lt, 0.40), (3, false, Cmp::Ge, -0.20), (3, false, Cmp::Lt, 0.00), (4, false, Cmp::Ge, -0.65), (4, false, Cmp::Lt, -0.45)] },
    Idea { name: "anti-corruption liberal", name_ru: "антикоррупционный либерал", family: "Russian liberal opposition", conds: &[(0, false, Cmp::Ge, 0.45), (0, false, Cmp::Lt, 0.90), (1, false, Cmp::Ge, 0.60), (1, false, Cmp::Lt, 0.85), (2, false, Cmp::Ge, 0.20), (2, false, Cmp::Lt, 0.45), (3, false, Cmp::Ge, -0.55), (3, false, Cmp::Lt, -0.25), (4, false, Cmp::Ge, -0.50), (4, false, Cmp::Lt, 0.25)] },
    Idea { name: "urbanist blogger", name_ru: "урбанист-блогер", family: "Russian liberal opposition", conds: &[(0, false, Cmp::Ge, 0.30), (0, false, Cmp::Lt, 0.55), (1, false, Cmp::Ge, 0.25), (1, false, Cmp::Lt, 0.80), (2, false, Cmp::Ge, 0.45), (2, false, Cmp::Lt, 0.70), (3, false, Cmp::Ge, -1.00), (3, false, Cmp::Lt, -0.55), (4, false, Cmp::Ge, -0.70), (4, false, Cmp::Lt, -0.45)] },
    Idea { name: "libertarian socialist", name_ru: "либертарный социалист", family: "Russian left", conds: &[(0, false, Cmp::Ge, 0.75), (0, false, Cmp::Lt, 0.95), (1, false, Cmp::Ge, 0.80), (1, false, Cmp::Le, 1.00), (2, false, Cmp::Ge, 0.35), (2, false, Cmp::Lt, 0.55), (3, false, Cmp::Ge, -0.40), (3, false, Cmp::Lt, -0.20), (4, false, Cmp::Ge, -0.60), (4, false, Cmp::Lt, -0.40)] },
    Idea { name: "Soviet left patriot", name_ru: "советский левый патриот", family: "Russian left", conds: &[(0, false, Cmp::Ge, -1.00), (0, false, Cmp::Lt, -0.50), (1, false, Cmp::Ge, -0.70), (1, false, Cmp::Lt, -0.40), (2, false, Cmp::Ge, -0.60), (2, false, Cmp::Lt, 0.10), (3, false, Cmp::Ge, -0.10), (3, false, Cmp::Lt, 0.15), (4, false, Cmp::Ge, 0.40), (4, false, Cmp::Lt, 0.75)] },
    Idea { name: "Kremlin conspiracy theorist", name_ru: "кремлёвский конспиролог", family: "Russian conspiracy / cosmism", conds: &[(0, false, Cmp::Ge, -0.85), (0, false, Cmp::Lt, -0.65), (1, false, Cmp::Ge, -0.80), (1, false, Cmp::Lt, -0.60), (2, false, Cmp::Ge, -0.50), (2, false, Cmp::Lt, -0.30), (3, false, Cmp::Ge, 0.55), (3, false, Cmp::Lt, 0.75), (4, false, Cmp::Ge, 0.25), (4, false, Cmp::Lt, 0.45)] },
    Idea { name: "Russian cosmist", name_ru: "русский космист", family: "Russian conspiracy / cosmism", conds: &[(0, false, Cmp::Ge, 0.40), (0, false, Cmp::Lt, 0.60), (1, false, Cmp::Ge, 0.10), (1, false, Cmp::Lt, 0.30), (2, false, Cmp::Ge, 0.85), (2, false, Cmp::Le, 1.00), (3, false, Cmp::Ge, 0.80), (3, false, Cmp::Le, 1.00), (4, false, Cmp::Ge, -0.10), (4, false, Cmp::Lt, 0.10)] },
    Idea { name: "neoreactionary (NRx)", name_ru: "неореакционер (NRx)", family: "Post-liberal right", conds: &[(0, false, Cmp::Ge, 0.55), (0, false, Cmp::Lt, 0.75), (1, false, Cmp::Ge, -0.80), (1, false, Cmp::Lt, -0.60), (2, false, Cmp::Ge, -0.50), (2, false, Cmp::Lt, -0.30), (3, false, Cmp::Ge, 0.20), (3, false, Cmp::Lt, 0.40), (4, false, Cmp::Ge, 0.10), (4, false, Cmp::Lt, 0.30)] },
    Idea { name: "Landian accelerationist", name_ru: "лэндианский акселерационист", family: "Post-liberal right", conds: &[(0, false, Cmp::Ge, 0.80), (0, false, Cmp::Le, 1.00), (1, false, Cmp::Ge, -0.43), (1, false, Cmp::Lt, -0.23), (2, false, Cmp::Ge, 0.15), (2, false, Cmp::Lt, 0.35), (3, false, Cmp::Ge, 0.80), (3, false, Cmp::Le, 1.00), (4, false, Cmp::Ge, 0.20), (4, false, Cmp::Lt, 0.40)] },
    Idea { name: "Bronze Age mindset (BAPist)", name_ru: "мышление Бронзового века (BAPist)", family: "Post-liberal right", conds: &[(0, false, Cmp::Ge, -0.10), (0, false, Cmp::Lt, 0.10), (1, false, Cmp::Ge, -1.00), (1, false, Cmp::Lt, -0.83), (2, false, Cmp::Ge, -0.65), (2, false, Cmp::Lt, -0.45), (3, false, Cmp::Ge, 0.70), (3, false, Cmp::Lt, 0.90), (4, false, Cmp::Ge, 0.50), (4, false, Cmp::Lt, 0.70)] },
    Idea { name: "MAGA populist", name_ru: "MAGA-популист", family: "Post-liberal right", conds: &[(0, false, Cmp::Ge, 0.25), (0, false, Cmp::Lt, 0.60), (1, false, Cmp::Ge, -0.65), (1, false, Cmp::Lt, -0.40), (2, false, Cmp::Ge, -0.45), (2, false, Cmp::Lt, -0.20), (3, false, Cmp::Ge, -0.25), (3, false, Cmp::Lt, 0.25), (4, false, Cmp::Ge, 0.50), (4, false, Cmp::Lt, 0.85)] },
    Idea { name: "alt-right identitarian", name_ru: "альтрайт-идентитарист", family: "Post-liberal right", conds: &[(0, false, Cmp::Ge, -0.70), (0, false, Cmp::Lt, -0.50), (1, false, Cmp::Ge, -1.00), (1, false, Cmp::Lt, -0.80), (2, false, Cmp::Ge, -0.63), (2, false, Cmp::Lt, -0.43), (3, false, Cmp::Ge, -0.40), (3, false, Cmp::Lt, -0.20), (4, false, Cmp::Ge, 0.20), (4, false, Cmp::Lt, 0.40)] },
    Idea { name: "manosphere strongman", name_ru: "маносферный силовик", family: "Post-liberal right", conds: &[(0, false, Cmp::Ge, 0.35), (0, false, Cmp::Lt, 0.55), (1, false, Cmp::Ge, -0.70), (1, false, Cmp::Lt, -0.50), (2, false, Cmp::Ge, -0.45), (2, false, Cmp::Lt, -0.25), (3, false, Cmp::Ge, -0.05), (3, false, Cmp::Lt, 0.15), (4, false, Cmp::Ge, 0.60), (4, false, Cmp::Lt, 0.80)] },
    Idea { name: "traditionalist self-help guru", name_ru: "традиционалист-коуч", family: "Post-liberal right", conds: &[(0, false, Cmp::Ge, 0.05), (0, false, Cmp::Lt, 0.25), (1, false, Cmp::Ge, -0.55), (1, false, Cmp::Lt, -0.35), (2, false, Cmp::Ge, -0.60), (2, false, Cmp::Lt, -0.40), (3, false, Cmp::Ge, 0.45), (3, false, Cmp::Lt, 0.65), (4, false, Cmp::Ge, 0.15), (4, false, Cmp::Lt, 0.35)] },
    Idea { name: "techno-monarchist", name_ru: "техномонархист", family: "Tech elite", conds: &[(0, false, Cmp::Ge, 0.65), (0, false, Cmp::Lt, 0.85), (1, false, Cmp::Ge, 0.15), (1, false, Cmp::Lt, 0.35), (2, false, Cmp::Ge, 0.85), (2, false, Cmp::Le, 1.00), (3, false, Cmp::Ge, 0.85), (3, false, Cmp::Le, 1.00), (4, false, Cmp::Ge, 0.25), (4, false, Cmp::Lt, 0.45)] },
    Idea { name: "venture accelerationist", name_ru: "венчурный акселерационист", family: "Tech elite", conds: &[(0, false, Cmp::Ge, 0.80), (0, false, Cmp::Le, 1.00), (1, false, Cmp::Ge, 0.15), (1, false, Cmp::Lt, 0.35), (2, false, Cmp::Ge, 0.45), (2, false, Cmp::Lt, 0.65), (3, false, Cmp::Ge, 0.30), (3, false, Cmp::Lt, 0.50), (4, false, Cmp::Ge, 0.10), (4, false, Cmp::Lt, 0.30)] },
    Idea { name: "techno-optimist (e/acc)", name_ru: "технооптимист (e/acc)", family: "Tech elite", conds: &[(0, false, Cmp::Ge, 0.45), (0, false, Cmp::Lt, 0.65), (1, false, Cmp::Ge, -0.10), (1, false, Cmp::Lt, 0.10), (2, false, Cmp::Ge, 0.85), (2, false, Cmp::Le, 1.00), (3, false, Cmp::Ge, 0.65), (3, false, Cmp::Lt, 0.85), (4, false, Cmp::Ge, 0.05), (4, false, Cmp::Lt, 0.25)] },
    Idea { name: "crypto-libertarian", name_ru: "криптолибертарианец", family: "Tech elite", conds: &[(0, false, Cmp::Ge, 0.50), (0, false, Cmp::Le, 1.00), (1, false, Cmp::Ge, 0.70), (1, false, Cmp::Le, 1.00), (2, false, Cmp::Ge, 0.55), (2, false, Cmp::Lt, 0.85), (3, false, Cmp::Ge, 0.40), (3, false, Cmp::Lt, 0.80), (4, false, Cmp::Ge, -0.70), (4, false, Cmp::Lt, -0.45)] },
    Idea { name: "defense-tech nationalist", name_ru: "оборонный технонационалист", family: "Tech elite", conds: &[(0, false, Cmp::Ge, 0.75), (0, false, Cmp::Lt, 0.95), (1, false, Cmp::Ge, 0.35), (1, false, Cmp::Lt, 0.55), (2, false, Cmp::Ge, 0.80), (2, false, Cmp::Le, 1.00), (3, false, Cmp::Ge, 0.20), (3, false, Cmp::Lt, 0.40), (4, false, Cmp::Ge, 0.75), (4, false, Cmp::Lt, 0.95)] },
    Idea { name: "technological republican", name_ru: "технологический республиканец", family: "Tech elite", conds: &[(0, false, Cmp::Ge, 0.35), (0, false, Cmp::Lt, 0.55), (1, false, Cmp::Ge, -0.20), (1, false, Cmp::Lt, 0.00), (2, false, Cmp::Ge, 0.55), (2, false, Cmp::Lt, 0.75), (3, false, Cmp::Ge, 0.45), (3, false, Cmp::Lt, 0.65), (4, false, Cmp::Ge, 0.70), (4, false, Cmp::Lt, 0.90)] },
    Idea { name: "singularitarian", name_ru: "сингулярианец", family: "Rationalists / governance", conds: &[(0, false, Cmp::Ge, -0.20), (0, false, Cmp::Lt, 0.00), (1, false, Cmp::Ge, 0.00), (1, false, Cmp::Lt, 0.20), (2, false, Cmp::Ge, 0.70), (2, false, Cmp::Lt, 0.90), (3, false, Cmp::Ge, 0.50), (3, false, Cmp::Lt, 0.70), (4, false, Cmp::Ge, -0.60), (4, false, Cmp::Lt, -0.40)] },
    Idea { name: "technocratic globalist", name_ru: "технократ-глобалист", family: "Rationalists / governance", conds: &[(0, false, Cmp::Ge, 0.00), (0, false, Cmp::Lt, 0.30), (1, false, Cmp::Ge, -0.40), (1, false, Cmp::Lt, 0.00), (2, false, Cmp::Ge, 0.25), (2, false, Cmp::Lt, 0.80), (3, false, Cmp::Ge, -0.70), (3, false, Cmp::Lt, 0.70), (4, false, Cmp::Ge, -1.00), (4, false, Cmp::Lt, -0.60)] },
    Idea { name: "critical theorist", name_ru: "критический теоретик", family: "Western left", conds: &[(0, false, Cmp::Ge, -0.85), (0, false, Cmp::Lt, -0.50), (1, false, Cmp::Ge, 0.35), (1, false, Cmp::Lt, 0.70), (2, false, Cmp::Ge, 0.05), (2, false, Cmp::Lt, 0.50), (3, false, Cmp::Ge, 0.20), (3, false, Cmp::Lt, 0.70), (4, false, Cmp::Ge, -0.70), (4, false, Cmp::Lt, -0.40)] },
    Idea { name: "universalist left", name_ru: "универсалистские левые", family: "Western left", conds: &[(0, false, Cmp::Ge, -0.85), (0, false, Cmp::Lt, -0.65), (1, false, Cmp::Ge, 0.80), (1, false, Cmp::Le, 1.00), (2, false, Cmp::Ge, 0.40), (2, false, Cmp::Lt, 0.60), (3, false, Cmp::Ge, -0.30), (3, false, Cmp::Lt, -0.10), (4, false, Cmp::Ge, -0.80), (4, false, Cmp::Lt, -0.60)] },
    Idea { name: "climate activist", name_ru: "климатический активист", family: "Western left", conds: &[(0, false, Cmp::Ge, -0.45), (0, false, Cmp::Lt, -0.25), (1, false, Cmp::Ge, 0.40), (1, false, Cmp::Lt, 0.60), (2, false, Cmp::Ge, -0.45), (2, false, Cmp::Lt, -0.25), (3, false, Cmp::Ge, -0.35), (3, false, Cmp::Lt, -0.15), (4, false, Cmp::Ge, -0.90), (4, false, Cmp::Lt, -0.70)] },
    Idea { name: "party-state modernizer", name_ru: "партийный государственник-модернизатор", family: "Non-Western powers", conds: &[(0, false, Cmp::Ge, -0.85), (0, false, Cmp::Lt, -0.65), (1, false, Cmp::Ge, -1.00), (1, false, Cmp::Lt, -0.90), (2, false, Cmp::Ge, 0.10), (2, false, Cmp::Lt, 0.30), (3, false, Cmp::Ge, 0.00), (3, false, Cmp::Lt, 0.20), (4, false, Cmp::Ge, 0.80), (4, false, Cmp::Le, 1.00)] },
    Idea { name: "Hindu-nationalist modernizer", name_ru: "хиндутва-модернизатор", family: "Non-Western powers", conds: &[(0, false, Cmp::Ge, 0.25), (0, false, Cmp::Lt, 0.45), (1, false, Cmp::Ge, -0.80), (1, false, Cmp::Lt, -0.60), (2, false, Cmp::Ge, 0.05), (2, false, Cmp::Lt, 0.25), (3, false, Cmp::Ge, 0.40), (3, false, Cmp::Lt, 0.60), (4, false, Cmp::Ge, 0.70), (4, false, Cmp::Lt, 0.90)] },
    Idea { name: "soviet-nostalgic autocrat", name_ru: "советско-ностальгический автократ", family: "Non-Western powers", conds: &[(0, false, Cmp::Ge, -0.90), (0, false, Cmp::Lt, -0.70), (1, false, Cmp::Ge, -1.00), (1, false, Cmp::Lt, -0.85), (2, false, Cmp::Ge, -0.45), (2, false, Cmp::Lt, -0.25), (3, false, Cmp::Ge, 0.05), (3, false, Cmp::Lt, 0.25), (4, false, Cmp::Ge, 0.70), (4, false, Cmp::Lt, 0.90)] },
    Idea { name: "Marxist-Leninist (vanguardist)", name_ru: "марксист-ленинец (авангардист)", family: "20th-century canon", conds: &[(0, false, Cmp::Ge, -1.00), (0, false, Cmp::Lt, -0.90), (1, false, Cmp::Ge, -1.00), (1, false, Cmp::Lt, -0.85), (2, false, Cmp::Ge, 0.10), (2, false, Cmp::Lt, 0.30), (3, false, Cmp::Ge, -0.30), (3, false, Cmp::Lt, -0.10), (4, false, Cmp::Ge, 0.40), (4, false, Cmp::Lt, 0.60)] },
    Idea { name: "Maoist", name_ru: "маоист", family: "20th-century canon", conds: &[(0, false, Cmp::Ge, -1.00), (0, false, Cmp::Lt, -0.90), (1, false, Cmp::Ge, -1.00), (1, false, Cmp::Lt, -0.90), (2, false, Cmp::Ge, -0.05), (2, false, Cmp::Lt, 0.15), (3, false, Cmp::Ge, -0.25), (3, false, Cmp::Lt, -0.05), (4, false, Cmp::Ge, 0.55), (4, false, Cmp::Lt, 0.75)] },
    Idea { name: "anarcho-communist", name_ru: "анархо-коммунист", family: "20th-century canon", conds: &[(0, false, Cmp::Ge, -0.95), (0, false, Cmp::Lt, -0.75), (1, false, Cmp::Ge, 0.75), (1, false, Cmp::Lt, 0.95), (2, false, Cmp::Ge, -0.05), (2, false, Cmp::Lt, 0.15), (3, false, Cmp::Ge, -0.30), (3, false, Cmp::Lt, -0.10), (4, false, Cmp::Ge, -0.40), (4, false, Cmp::Lt, -0.20)] },
    Idea { name: "Evolian traditionalist", name_ru: "эволианский традиционалист", family: "20th-century canon", conds: &[(0, false, Cmp::Ge, -0.95), (0, false, Cmp::Lt, -0.75), (1, false, Cmp::Ge, -1.00), (1, false, Cmp::Lt, -0.85), (2, false, Cmp::Ge, -0.95), (2, false, Cmp::Lt, -0.75), (3, false, Cmp::Ge, 0.80), (3, false, Cmp::Le, 1.00), (4, false, Cmp::Ge, 0.45), (4, false, Cmp::Lt, 0.65)] },
    Idea { name: "classical liberal", name_ru: "классический либерал", family: "20th-century canon", conds: &[(0, false, Cmp::Ge, 0.85), (0, false, Cmp::Le, 1.00), (1, false, Cmp::Ge, 0.65), (1, false, Cmp::Lt, 0.85), (2, false, Cmp::Ge, 0.05), (2, false, Cmp::Lt, 0.25), (3, false, Cmp::Ge, -0.40), (3, false, Cmp::Lt, -0.20), (4, false, Cmp::Ge, -0.65), (4, false, Cmp::Lt, -0.45)] },
    Idea { name: "state conservative émigré", name_ru: "государственник-эмигрант", family: "20th-century canon", conds: &[(0, false, Cmp::Ge, -0.50), (0, false, Cmp::Lt, -0.30), (1, false, Cmp::Ge, -1.00), (1, false, Cmp::Lt, -0.80), (2, false, Cmp::Ge, -0.80), (2, false, Cmp::Lt, -0.60), (3, false, Cmp::Ge, 0.45), (3, false, Cmp::Lt, 0.65), (4, false, Cmp::Ge, 0.70), (4, false, Cmp::Lt, 0.90)] },
    Idea { name: "anti-totalitarian conservative", name_ru: "антитоталитарный консерватор", family: "20th-century canon", conds: &[(0, false, Cmp::Ge, -0.20), (0, false, Cmp::Lt, 0.00), (1, false, Cmp::Ge, 0.25), (1, false, Cmp::Lt, 0.45), (2, false, Cmp::Ge, -0.80), (2, false, Cmp::Lt, -0.60), (3, false, Cmp::Ge, 0.35), (3, false, Cmp::Lt, 0.55), (4, false, Cmp::Ge, -0.45), (4, false, Cmp::Lt, -0.25)] },
    Idea { name: "authoritarian realist", name_ru: "авторитарный реалист", family: "20th-century canon", conds: &[(0, false, Cmp::Ge, 0.00), (0, false, Cmp::Lt, 0.20), (1, false, Cmp::Ge, -1.00), (1, false, Cmp::Lt, -0.80), (2, false, Cmp::Ge, -0.40), (2, false, Cmp::Lt, -0.20), (3, false, Cmp::Ge, 0.00), (3, false, Cmp::Lt, 0.20), (4, false, Cmp::Ge, 0.75), (4, false, Cmp::Lt, 0.95)] },
    Idea { name: "fascist corporatist", name_ru: "фашист-корпоративист", family: "20th-century canon", conds: &[(0, false, Cmp::Ge, -0.45), (0, false, Cmp::Lt, -0.25), (1, false, Cmp::Ge, -1.00), (1, false, Cmp::Lt, -0.85), (2, false, Cmp::Ge, 0.15), (2, false, Cmp::Lt, 0.35), (3, false, Cmp::Ge, 0.70), (3, false, Cmp::Lt, 0.90), (4, false, Cmp::Ge, 0.90), (4, false, Cmp::Le, 1.00)] },
    Idea { name: "national socialist", name_ru: "национал-социалист", family: "20th-century canon", conds: &[(0, false, Cmp::Ge, -0.50), (0, false, Cmp::Lt, -0.30), (1, false, Cmp::Ge, -1.00), (1, false, Cmp::Lt, -0.90), (2, false, Cmp::Ge, -0.40), (2, false, Cmp::Lt, -0.20), (3, false, Cmp::Ge, 0.80), (3, false, Cmp::Le, 1.00), (4, false, Cmp::Ge, 0.90), (4, false, Cmp::Le, 1.00)] },
    Idea { name: "guerrilla revolutionary", name_ru: "партизанский революционер", family: "20th-century canon", conds: &[(0, false, Cmp::Ge, -1.00), (0, false, Cmp::Lt, -0.80), (1, false, Cmp::Ge, -0.65), (1, false, Cmp::Lt, -0.45), (2, false, Cmp::Ge, 0.05), (2, false, Cmp::Lt, 0.25), (3, false, Cmp::Ge, 0.30), (3, false, Cmp::Lt, 0.50), (4, false, Cmp::Ge, -0.30), (4, false, Cmp::Lt, -0.10)] },
    Idea { name: "wartime national liberal", name_ru: "военный национальный либерал", family: "Contemporary world", conds: &[(0, false, Cmp::Ge, 0.25), (0, false, Cmp::Lt, 0.45), (1, false, Cmp::Ge, 0.10), (1, false, Cmp::Lt, 0.30), (2, false, Cmp::Ge, 0.40), (2, false, Cmp::Lt, 0.60), (3, false, Cmp::Ge, -0.40), (3, false, Cmp::Lt, -0.20), (4, false, Cmp::Ge, 0.35), (4, false, Cmp::Lt, 0.55)] },
    Idea { name: "anarcho-capitalist", name_ru: "анархо-капиталист", family: "Contemporary world", conds: &[(0, false, Cmp::Ge, 0.90), (0, false, Cmp::Le, 1.00), (1, false, Cmp::Ge, 0.85), (1, false, Cmp::Le, 1.00), (2, false, Cmp::Ge, 0.20), (2, false, Cmp::Lt, 0.40), (3, false, Cmp::Ge, 0.10), (3, false, Cmp::Lt, 0.30), (4, false, Cmp::Ge, 0.00), (4, false, Cmp::Lt, 0.20)] },
    Idea { name: "religious universalist", name_ru: "религиозный универсалист", family: "Contemporary world", conds: &[(0, false, Cmp::Ge, -0.60), (0, false, Cmp::Lt, -0.40), (1, false, Cmp::Ge, 0.10), (1, false, Cmp::Lt, 0.30), (2, false, Cmp::Ge, -0.35), (2, false, Cmp::Lt, -0.15), (3, false, Cmp::Ge, 0.75), (3, false, Cmp::Lt, 0.95), (4, false, Cmp::Ge, -0.80), (4, false, Cmp::Lt, -0.60)] },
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
    /// Euclidean gap between the profile and the box. Zero when the profile
    /// sits inside; otherwise the root sum of squares of the violated margins.
    pub fn distance(&self, vector: &[f64; Axis::ALL.len()]) -> f64 {
        self.conds
            .iter()
            .map(|&(axis, absolute, comparison, threshold)| {
                let value = if absolute { vector[axis].abs() } else { vector[axis] };
                let gap = if matches!(comparison, Cmp::Lt | Cmp::Le) {
                    value - threshold
                } else {
                    threshold - value
                };
                gap.max(0.0)
            })
            .map(|gap| gap * gap)
            .sum::<f64>()
            .sqrt()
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

pub const MAX_NEARBY: usize = 3;

/// Nearest labels for a profile no box contains: one per family, closest
/// first. `rank` stays exact; the UI falls back to this only when it empties.
pub fn closest(vector: &[f64; Axis::ALL.len()]) -> Vec<(&'static Idea, f64)> {
    let mut scored: Vec<(&'static Idea, f64)> = IDEAS
        .iter()
        .map(|idea| (idea, idea.distance(vector)))
        .collect();
    scored.sort_by(|a, b| {
        a.1.partial_cmp(&b.1)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| a.0.name.cmp(b.0.name))
    });
    let mut seen: Vec<&'static str> = Vec::new();
    let mut picked = Vec::new();
    for (idea, distance) in scored {
        if seen.contains(&idea.family) {
            continue;
        }
        seen.push(idea.family);
        picked.push((idea, distance));
        if picked.len() == MAX_NEARBY {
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
    use super::{assess, closest, IDEAS, MAX_NEARBY};
    use crate::axis::Axis;

    #[test]
    fn table_is_well_formed() {
        assert!(IDEAS.len() > 40);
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
    fn every_figure_matches_a_label() {
        for figure in crate::vectors::FIGURES {
            assert!(
                !assess(&figure.vector).is_empty(),
                "{} has no label",
                figure.name
            );
        }
    }

    #[test]
    fn closest_fills_in_when_nothing_matches() {
        let vector = [0.0; Axis::ALL.len()];
        let nearby = closest(&vector);
        assert_eq!(nearby.len(), MAX_NEARBY);
        assert!(nearby.iter().all(|&(_, d)| d > 0.0));
        assert!(nearby.windows(2).all(|w| w[0].0.family != w[1].0.family));
    }
}
