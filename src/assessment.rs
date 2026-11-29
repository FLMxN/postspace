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
        axis: Axis::Market,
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
        axis: Axis::Market,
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
            "Aging is a disease and should be cured, whatever it costs the social order.",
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
        axis: Axis::Obscurity,
        pole: Pole::Positive,
        prompts: &[
            "Political truth arrives as myth, cipher and symptom, not as policy memoranda.",
            "A movement that becomes legible to the state has already been defeated.",
            "Irony is the honest register for politics under total surveillance.",
            "Manifestos beat programmes: a movement needs a myth before it needs a budget.",
            "Contradiction in a theory is often the sign that it has touched something real.",
            "Jargon is an initiation rite and should be defended as one.",
            "Opaque language protects an idea from being flattened by administrators.",
            "Some political experience is transmitted by ritual rather than by argument.",
        ],
    },
    QuestionGroup {
        axis: Axis::Obscurity,
        pole: Pole::Negative,
        prompts: &[
            "A claim that cannot be operationalised should be dropped, however beautiful.",
            "Plain language is a political duty, not a stylistic preference.",
            "Ambiguity is where demagogues and bullshitters hide.",
            "Each concept in a manifesto should have a measurable referent.",
            "Forecasts should be published with dates and probabilities so they can fail in public.",
            "Write so that a hostile reader can restate your case fairly.",
            "Boring clarity is worth more than brilliant fog.",
            "Metaphors belong in poetry, not in statutes.",
        ],
    },
    QuestionGroup {
        axis: Axis::Revolutionism,
        pole: Pole::Positive,
        prompts: &[
            "The present order cannot be reformed from within; it has to be broken and rebuilt.",
            "A general strike that halts the economy is legitimate political speech.",
            "Debts owed by households and states should be cancelled by decree.",
            "Dual power — parallel courts, clinics and schools — is how a regime is replaced.",
            "A constitutional convention should rewrite the rules from scratch instead of amending them.",
            "Land and infrastructure built on expropriated ground should be returned, not compensated.",
            "Institutions that have failed for a generation deserve abolition rather than reform.",
            "The police should be dissolved and replaced by community protection.",
        ],
    },
    QuestionGroup {
        axis: Axis::Revolutionism,
        pole: Pole::Negative,
        prompts: &[
            "Utopian ruptures end in terror; incremental reform is the durable kind of change.",
            "Constitutional continuity is worth more than a single policy victory.",
            "Pilot programmes, sunset clauses and evaluation are how real change happens.",
            "Compromise is the substance of politics, not its betrayal.",
            "A generation of patient institutional work beats a year of street energy.",
            "Revolution is a luxury affordable to those with little to lose.",
            "Reformers should take power through existing parties and courts rather than around them.",
            "Sudden breaks with the past usually restore the things they set out to destroy.",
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
