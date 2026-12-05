//! Reference figure vectors for similarity matching.
//!
//! The roster is curated rather than encyclopaedic: 60 figures in 17 clusters.
//! Roughly half are Russian 21st-century: Kremlin power, the imperial right,
//! street ultras, technocrats, business and IT, liberal opposition, the left,
//! conspiracies and cosmists. A third are world 21st-century: post-liberal
//! right, tech elite, rationalists, global governance, the left, non-Western
//! powers. The rest are a 20th-century canon (Lenin, Mao, Makhno, Ilyin,
//! Solzhenitsyn, Evola, Hayek, Foucault, Schmitt) that anchors the outer poles.
//!
//! Every vector is hand-assigned in scripts/gen_figures.py, which regenerates
//! this file: edit the table there, not the FIGURES array here.

use crate::axis::Axis;

#[derive(Clone, Copy, Debug)]
pub struct Figure {
    pub name: &'static str,
    #[allow(dead_code)] // web label
    pub name_ru: &'static str,
    pub vector: [f64; Axis::ALL.len()],
}

const fn profile(
    name: &'static str,
    name_ru: &'static str,
    market: f64,
    autonomy: f64,
    progress: f64,
    cosmism: f64,
    power: f64,
) -> Figure {
    let mut vector = [0.0; Axis::ALL.len()];
    vector[Axis::Economy.index()] = market;
    vector[Axis::Autonomy.index()] = autonomy;
    vector[Axis::Progress.index()] = progress;
    vector[Axis::Cosmism.index()] = cosmism;
    vector[Axis::Exopolitics.index()] = power;
    Figure { name, name_ru, vector }
}


pub const FIGURES: &[Figure] = &[
    // ── Русская власть и вертикаль ────────────────────────────────────────
    profile(
        "Vladimir Putin",
        "Владимир Путин",
        -0.45,
        -0.92,
        -0.1,
        0.05,
        0.9,
    ),
    profile(
        "Vladislav Surkov",
        "Владислав Сурков",
        -0.55,
        -0.75,
        0.15,
        0.7,
        0.7,
    ),
    profile(
        "Dmitry Medvedev",
        "Дмитрий Медведев",
        -0.2,
        -0.8,
        -0.15,
        0.1,
        0.75,
    ),
    profile(
        "Sergey Karaganov",
        "Сергей Караганов",
        -0.3,
        -0.55,
        0.0,
        0.25,
        1.0,
    ),
    profile(
        "Vladimir Solovyov",
        "Владимир Соловьёв",
        -0.4,
        -0.95,
        -0.3,
        0.45,
        0.95,
    ),
    // ── Русская империя и православие ─────────────────────────────────────
    profile(
        "Alexander Dugin",
        "Александр Дугин",
        -0.85,
        -0.95,
        -0.65,
        0.9,
        0.9,
    ),
    profile(
        "Alexander Prokhanov",
        "Александр Проханов",
        -0.85,
        -0.9,
        -0.45,
        0.75,
        0.9,
    ),
    profile(
        "Konstantin Malofeev",
        "Константин Малофеев",
        -0.15,
        -0.85,
        -0.6,
        0.6,
        0.85,
    ),
    profile(
        "Nikita Mikhalkov",
        "Никита Михалков",
        -0.4,
        -0.8,
        -0.7,
        0.5,
        0.7,
    ),
    // ── Ирредентисты и нацболы ────────────────────────────────────────────
    profile(
        "Igor Strelkov",
        "Игорь Стрелков",
        -0.6,
        -0.95,
        -0.45,
        0.1,
        1.0,
    ),
    profile(
        "Eduard Limonov",
        "Эдуард Лимонов",
        -0.8,
        -0.55,
        -0.3,
        0.45,
        0.75,
    ),
    profile(
        "Zakhar Prilepin",
        "Захар Прилепин",
        -0.7,
        -0.85,
        -0.3,
        0.55,
        0.8,
    ),
    // ── Русский ультрас ───────────────────────────────────────────────────
    profile(
        "Maxim Martsinkevich (Tesak)",
        "Максим Марцинкевич (Тесак)",
        -0.45,
        -0.9,
        -0.55,
        -0.15,
        0.6,
    ),
    profile(
        "Egor Prosvirnin",
        "Егор Просвирнин",
        -0.3,
        -0.8,
        -0.4,
        0.3,
        0.6,
    ),
    // ── Технократы и госкапитализм ────────────────────────────────────────
    profile(
        "German Gref",
        "Герман Греф",
        0.7,
        -0.25,
        0.55,
        -0.1,
        0.0,
    ),
    profile(
        "Alexei Kudrin",
        "Алексей Кудрин",
        0.8,
        0.25,
        0.35,
        -0.35,
        -0.3,
    ),
    profile(
        "Yevgeny Prigozhin",
        "Евгений Пригожин",
        -0.4,
        -0.9,
        -0.1,
        -0.2,
        0.9,
    ),
    // ── Русский бизнес и IT ───────────────────────────────────────────────
    profile(
        "Pavel Durov",
        "Павел Дуров",
        0.75,
        0.9,
        0.5,
        0.25,
        -0.5,
    ),
    profile(
        "Oleg Tinkov",
        "Олег Тиньков",
        0.95,
        0.35,
        0.3,
        -0.5,
        -0.65,
    ),
    profile(
        "Arkady Volozh",
        "Аркадий Волож",
        0.8,
        0.35,
        0.7,
        0.15,
        -0.55,
    ),
    profile(
        "Mikhail Khodorkovsky",
        "Михаил Ходорковский",
        0.85,
        0.55,
        0.3,
        -0.1,
        -0.55,
    ),
    // ── Русская либеральная оппозиция ─────────────────────────────────────
    profile(
        "Alexei Navalny",
        "Алексей Навальный",
        0.55,
        0.75,
        0.3,
        -0.35,
        0.15,
    ),
    profile(
        "Garry Kasparov",
        "Гарри Каспаров",
        0.8,
        0.7,
        0.35,
        -0.45,
        -0.4,
    ),
    // ── Русские блогеры и урбанисты ───────────────────────────────────────
    profile(
        "Maxim Kats",
        "Максим Кац",
        0.45,
        0.7,
        0.55,
        -0.65,
        -0.6,
    ),
    profile(
        "Ilya Varlamov",
        "Илья Варламов",
        0.4,
        0.35,
        0.6,
        -0.9,
        -0.55,
    ),
    // ── Русские левые ─────────────────────────────────────────────────────
    profile(
        "Mikhail Svetov",
        "Михаил Светов",
        0.85,
        0.9,
        0.45,
        -0.3,
        -0.5,
    ),
    profile(
        "Nikolay Platoshkin",
        "Николай Платошкин",
        -0.95,
        -0.5,
        0.0,
        0.05,
        0.5,
    ),
    profile(
        "Dmitry Puchkov (Goblin)",
        "Дмитрий Пучков (Гоблин)",
        -0.6,
        -0.6,
        -0.5,
        0.0,
        0.65,
    ),
    // ── Русские конспирологи и космисты ───────────────────────────────────
    profile(
        "Mikhail Khazin",
        "Михаил Хазин",
        -0.75,
        -0.7,
        -0.4,
        0.65,
        0.35,
    ),
    profile(
        "Dmitry Itskov",
        "Дмитрий Ицков",
        0.5,
        0.2,
        0.95,
        0.9,
        0.0,
    ),
    // ── Мир: постлиберальные правые ───────────────────────────────────────
    profile(
        "Curtis Yarvin (Mencius Moldbug)",
        "Кёртис Ярвин (Менций Молдбог)",
        0.65,
        -0.7,
        -0.4,
        0.3,
        0.2,
    ),
    profile(
        "Nick Land",
        "Ник Лэнд",
        0.9,
        -0.33,
        0.25,
        0.9,
        0.3,
    ),
    profile(
        "Bronze Age Pervert (Costin Alamariu)",
        "Bronze Age Pervert (Костадин Аламариу)",
        0.0,
        -0.93,
        -0.55,
        0.8,
        0.6,
    ),
    profile(
        "Nick Fuentes",
        "Ник Фуэнтес",
        -0.6,
        -0.9,
        -0.53,
        -0.3,
        0.3,
    ),
    profile(
        "Donald Trump",
        "Дональд Трамп",
        0.5,
        -0.5,
        -0.35,
        -0.15,
        0.75,
    ),
    profile(
        "JD Vance",
        "Джей Ди Вэнс",
        0.35,
        -0.55,
        -0.3,
        0.15,
        0.6,
    ),
    profile(
        "Andrew Tate",
        "Эндрю Тейт",
        0.45,
        -0.6,
        -0.35,
        0.05,
        0.7,
    ),
    profile(
        "Jordan Peterson",
        "Джордан Питерсон",
        0.15,
        -0.45,
        -0.5,
        0.55,
        0.25,
    ),
    // ── Мир: техноэлита ───────────────────────────────────────────────────
    profile(
        "Elon Musk",
        "Илон Маск",
        0.75,
        0.25,
        0.95,
        0.95,
        0.35,
    ),
    profile(
        "Peter Thiel",
        "Питер Тиль",
        0.9,
        0.25,
        0.55,
        0.4,
        0.2,
    ),
    profile(
        "Sam Altman",
        "Сэм Альтман",
        0.55,
        0.0,
        0.95,
        0.75,
        0.15,
    ),
    profile(
        "Vitalik Buterin",
        "Виталик Бутерин",
        0.6,
        0.8,
        0.65,
        0.7,
        -0.6,
    ),
    profile(
        "Balaji Srinivasan",
        "Баладжи Сринивасан",
        0.9,
        0.9,
        0.75,
        0.5,
        -0.55,
    ),
    // ── Мир: рационалисты и управление ────────────────────────────────────
    profile(
        "Eliezer Yudkowsky",
        "Элиезер Юдковский",
        -0.1,
        0.1,
        0.8,
        0.6,
        -0.5,
    ),
    profile(
        "Ursula von der Leyen",
        "Урсула фон дер Ляйен",
        0.2,
        -0.3,
        0.35,
        -0.6,
        -0.9,
    ),
    profile(
        "Yuval Noah Harari",
        "Юваль Ной Харари",
        0.1,
        -0.1,
        0.7,
        0.6,
        -0.7,
    ),
    // ── Мир: левые и климат ───────────────────────────────────────────────
    profile(
        "Noam Chomsky",
        "Ноам Хомский",
        -0.75,
        0.9,
        0.5,
        -0.2,
        -0.7,
    ),
    profile(
        "Slavoj Žižek",
        "Славой Жижек",
        -0.75,
        0.45,
        0.15,
        0.6,
        -0.5,
    ),
    profile(
        "Greta Thunberg",
        "Грета Тунберг",
        -0.35,
        0.5,
        -0.35,
        -0.25,
        -0.8,
    ),
    // ── Мир: незападные державы ───────────────────────────────────────────
    profile(
        "Xi Jinping",
        "Си Цзиньпин",
        -0.75,
        -1.0,
        0.2,
        0.1,
        0.9,
    ),
    profile(
        "Narendra Modi",
        "Нарендра Моди",
        0.35,
        -0.7,
        0.15,
        0.5,
        0.8,
    ),
    // ── XX век: Россия ────────────────────────────────────────────────────
    profile(
        "Vladimir Lenin",
        "Владимир Ленин",
        -1.0,
        -0.95,
        0.2,
        -0.2,
        0.5,
    ),
    profile(
        "Nestor Makhno",
        "Нестор Махно",
        -0.85,
        0.85,
        0.05,
        -0.2,
        -0.3,
    ),
    profile(
        "Ivan Ilyin",
        "Иван Ильин",
        -0.4,
        -0.9,
        -0.7,
        0.55,
        0.8,
    ),
    profile(
        "Aleksandr Solzhenitsyn",
        "Александр Солженицын",
        -0.1,
        0.35,
        -0.7,
        0.45,
        -0.35,
    ),
    // ── XX век: мир ───────────────────────────────────────────────────────
    profile(
        "Mao Zedong",
        "Мао Цзэдун",
        -1.0,
        -1.0,
        0.05,
        -0.15,
        0.65,
    ),
    profile(
        "Julius Evola",
        "Юлиус Эвола",
        -0.85,
        -0.95,
        -0.85,
        0.9,
        0.55,
    ),
    profile(
        "Friedrich Hayek",
        "Фридрих Хайек",
        0.95,
        0.75,
        0.15,
        -0.3,
        -0.55,
    ),
    profile(
        "Michel Foucault",
        "Мишель Фуко",
        -0.6,
        0.6,
        0.4,
        0.3,
        -0.6,
    ),
    profile(
        "Carl Schmitt",
        "Карл Шмитт",
        0.1,
        -0.9,
        -0.3,
        0.1,
        0.85,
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
