use crate::axis::Axis;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Pole {
    Positive,
    Negative,
}

impl Pole {
    pub const fn multiplier(self) -> f64 {
        match self {
            Self::Positive => 1.0,
            Self::Negative => -1.0,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Question {
    pub text: &'static str,
    pub axis: Axis,
    pub pole: Pole,
}

struct QuestionGroup {
    axis: Axis,
    pole: Pole,
    prompts: &'static [&'static str],
}

const QUESTION_GROUPS: &[QuestionGroup] = &[
    QuestionGroup {
        axis: Axis::Economy,
        pole: Pole::Positive,
        prompts: &[
            "Central banks should be abolished and money left to private issuers.",
            "Zoning boards should be scrapped so anyone can build housing on their own plot.",
            "Minimum-wage laws price the least employable out of work and should be repealed.",
            "Welfare should give way to mutual aid, church charity and remittances.",
            "Roads, courts and policing would work better as subscription services than as tax monopolies.",
            "Firms should be free to trade organs, surrogacy and labour on whatever terms the parties accept.",
            "Insolvent states should be allowed to default and dissolve instead of being bailed out.",
            "Charter cities and seasteads are the realistic exit from bad government.",
        ],
    },
    QuestionGroup {
        axis: Axis::Economy,
        pole: Pole::Negative,
        prompts: &[
            "Landlords who hold housing empty should lose the property to the tenants who need it.",
            "Strategic sectors — energy, water, platforms — should be expropriated and run by their workers.",
            "Prices for housing, medicine and fuel should be capped by law, whatever the shortage.",
            "Inheritance above a modest threshold should return to the commons.",
            "Tech monopolies should be broken up and their infrastructure turned into public utilities.",
            "The state should guarantee a job, a home and a clinic to everyone who asks.",
            "Advertising and consumer credit should be restricted as forms of manipulation.",
            "Rationing essential goods in an ecological crisis is fairer than letting prices decide.",
        ],
    },
    QuestionGroup {
        axis: Axis::Autonomy,
        pole: Pole::Positive,
        prompts: &[
            "Juries should be free to acquit against the law and against the judge's instructions.",
            "Neighbourhoods should be able to secede from the city and write their own rules.",
            "Encryption the state cannot break is a condition of a free society.",
            "Mandatory national service is conscription under a friendlier name and should be refused.",
            "Border controls should be abolished; the freedom to move is the first freedom.",
            "Whistleblowers who expose state crimes should be immune from prosecution.",
            "Squatting a building that its owner abandoned is a legitimate claim.",
            "Judges, prosecutors and police chiefs should be removable by petition.",
        ],
    },
    QuestionGroup {
        axis: Axis::Autonomy,
        pole: Pole::Negative,
        prompts: &[
            "In an emergency the executive should rule by decree for as long as the emergency lasts.",
            "Speech that undermines public trust in elections should be removed by regulators.",
            "Adults should be required to carry a biometric identity linked to their online accounts.",
            "Preventive detention of dangerous persons is worth the loss of trial rights.",
            "Anonymous accounts should be banned; a person online should be a known person.",
            "Protest that blocks infrastructure should be treated as sabotage.",
            "The state should license journalists and define what counts as news.",
            "A single party that can plan for decades beats rotating coalitions.",
        ],
    },
    QuestionGroup {
        axis: Axis::Progress,
        pole: Pole::Positive,
        prompts: &[
            "Ageing is a disease and should be cured, whatever it costs the social order.",
            "Editing the genome of a child before birth should be routine rather than exceptional.",
            "Minds should be copied, merged and run on other substrates as ordinary engineering.",
            "Artificial wombs and communal nurseries should replace the family as the unit of reproduction.",
            "Where an algorithm governs better than an assembly, the algorithm should govern.",
            "Mood-altering implants are a reasonable way to make people fit for modern work.",
            "Rewilding is nostalgia; the biosphere should be engineered to whatever serves flourishing.",
            "Humanity should leave Earth rather than treat this planet as the limit.",
        ],
    },
    QuestionGroup {
        axis: Axis::Progress,
        pole: Pole::Negative,
        prompts: &[
            "Industrial civilisation should be dismantled and replaced by small agrarian communities.",
            "Editing human genes is a boundary that medicine should refuse to cross.",
            "Mortality, sex and suffering are what make a life intelligible, not obstacles to remove.",
            "Chatbots that imitate persons should be banned outright.",
            "Cities have grown past the human scale and should be broken up.",
            "A society that cannot feed itself without global supply chains is already lost.",
            "Ceremony, hierarchy and inherited religion are the durable bonds of a polity.",
            "Medical research should aim at health, not at surpassing the given body.",
        ],
    },
    QuestionGroup {
        axis: Axis::Cosmism,
        pole: Pole::Positive,
        prompts: &[
            "Politics that fits inside one lifetime is bookkeeping, not politics.",
            "A state without a cosmology is a cash register with a flag.",
            "Deep time belongs in political argument: the archaic past as much as the far future.",
            "Myth and ritual carry more political force than statutes do.",
            "The place of the species in the cosmos is a proper object of public policy.",
            "A programme should aim at a different human condition, not at better services.",
            "A movement without a vision of the end of history is a lobby with flags.",
            "Occult, mythic and speculative material belongs in a serious political canon.",
        ],
    },
    QuestionGroup {
        axis: Axis::Cosmism,
        pole: Pole::Negative,
        prompts: &[
            "The business of a state is the ordinary: roads, prices, waiting times, pensions.",
            "A programme that cannot be costed and delivered inside a decade is a fantasy.",
            "Politics is housekeeping at scale, and housekeeping is a decent trade.",
            "Space, deep time and civilisational destiny distract from problems that can be fixed this winter.",
            "Public argument should stay inside the register of the life it governs.",
            "When a proposal invokes the destiny of humanity, its budget has not been read.",
            "Competent regulation improves more lives than a civilisational project does.",
            "Serious politics measures itself by the quality of ordinary days.",
        ],
    },
    QuestionGroup {
        axis: Axis::Exopolitics,
        pole: Pole::Positive,
        prompts: &[
            "Sovereignty is not up for negotiation with treaty bodies, currency unions or foreign courts.",
            "Great powers have a duty to impose order on failed states, with a mandate or without.",
            "Military spending is the price of being taken seriously, not a cost to be trimmed.",
            "Citizenship is an inheritance, not a service contract open to customers.",
            "When a neighbour's collapse spills over the border, the army is the fitting instrument, not the aid agency.",
            "A country with no enemies is a country nobody fears, and so a country nobody defends.",
            "Deterrence beats diplomacy because a credible threat is what actually gets believed.",
            "The nation is the unit of solidarity that has made people die for strangers.",
        ],
    },
    QuestionGroup {
        axis: Axis::Exopolitics,
        pole: Pole::Negative,
        prompts: &[
            "Borders are an administrative inconvenience, not a moral fact.",
            "No patch of territory is worth a conscript's life.",
            "A war that ends, ends at a table, whatever was spent getting there.",
            "Foreign intervention manufactures more enemies than it removes.",
            "A budget that funds tanks before classrooms has already picked a side.",
            "Obligations run to humanity first and to the state last.",
            "Sanctions and invasions are the resort of diplomats who cannot negotiate.",
            "Shared institutions, not shared enemies, keep the peace.",
        ],
    },
];

pub fn all_questions() -> Vec<Question> {
    QUESTION_GROUPS
        .iter()
        .flat_map(|group| {
            group.prompts.iter().map(move |text| Question {
                text: *text,
                axis: group.axis,
                pole: group.pole,
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::{all_questions, Pole};
    use crate::axis::Axis;

    /// Wording that turns a position into a thought-terminating slogan: an
    /// absolute quantifier flattens the response distribution instead of
    /// measuring it.
    const FORBIDDEN: [&str; 10] = [
        " all ",
        " every ",
        " only ",
        " none ",
        " never ",
        " always ",
        " any ",
        " entire",
        " sole ",
        " nothing ",
    ];

    const QUESTIONS_JSON: &str = include_str!("questions.json");
    const QUESTIONS_RU_JSON: &str = include_str!("questions.ru.json");

    #[test]
    fn bank_is_balanced() {
        let questions = all_questions();
        assert_eq!(questions.len(), 80);
        for axis in Axis::ALL {
            let on_axis = questions.iter().filter(|q| q.axis == axis).count();
            assert_eq!(on_axis, 16, "{} has {} items", axis.name(), on_axis);
            for pole in [Pole::Positive, Pole::Negative] {
                let count = questions
                    .iter()
                    .filter(|q| q.axis == axis && q.pole == pole)
                    .count();
                assert_eq!(count, 8, "{} {:?} has {} items", axis.name(), pole, count);
            }
        }
    }

    #[test]
    fn prompts_avoid_absolutist_quantifiers() {
        for question in all_questions() {
            let text = format!(" {} ", question.text.to_lowercase());
            for word in FORBIDDEN {
                assert!(
                    !text.contains(word),
                    "{}: {:?} reads as an absolute claim ({word:?})",
                    question.axis.name(),
                    question.text
                );
            }
        }
    }

    #[test]
    fn questions_json_matches_the_rust_bank() {
        for question in all_questions() {
            assert!(
                QUESTIONS_JSON.contains(question.text),
                "questions.json is out of sync: {}",
                question.text
            );
        }
        assert_eq!(QUESTIONS_JSON.matches("\"text\"").count(), 80);
        assert_eq!(
            QUESTIONS_RU_JSON.lines().filter(|l| l.starts_with("  \"")).count(),
            80
        );
    }
}
