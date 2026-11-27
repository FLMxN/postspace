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
            "Private firms should generally be free to set their own prices without asking a regulator.",
            "Competition between private providers tends to serve consumers better than a public monopoly.",
            "Most state-owned enterprises would do better under private ownership.",
            "Lower taxes on business investment tend to raise wages over time.",
            "People should be able to buy and sell ordinary goods and services without a licence.",
            "Services like energy and transport usually improve when private firms can enter the market.",
        ],
    },
    QuestionGroup {
        axis: Axis::Market,
        pole: Pole::Negative,
        prompts: &[
            "Water, power and public transport are better run as public utilities.",
            "Government should set a legal floor on wages in low-paid sectors.",
            "Some industries are too important to be left to private owners.",
            "Public funding should guarantee healthcare access regardless of income.",
            "Higher taxes on large fortunes are a reasonable way to pay for public services.",
            "Rent controls are a fair response when housing becomes unaffordable.",
        ],
    },
    QuestionGroup {
        axis: Axis::Liberty,
        pole: Pole::Positive,
        prompts: &[
            "People should be free to criticise the government without legal consequences.",
            "Peaceful protest should not require a permit from the authorities.",
            "Adults should be able to take the drugs they choose, with treatment rather than prison for misuse.",
            "Consensual personal and sexual choices should lie outside the scope of criminal law.",
            "Courts should strike down speech restrictions that do not prevent concrete harm.",
            "Police should need a warrant to read private messages and correspondence.",
        ],
    },
    QuestionGroup {
        axis: Axis::Liberty,
        pole: Pole::Negative,
        prompts: &[
            "Police should be able to search a home without a warrant when a serious crime is suspected.",
            "In a declared emergency the state may hold suspects without charge for a limited period.",
            "Publishing material that deliberately insults a religion should be prosecutable.",
            "Authorities should be able to require a permit before large public gatherings.",
            "During an epidemic or a war, restricting movement and assembly is a reasonable price.",
            "Verified identity for social media accounts is a reasonable limit on anonymity.",
        ],
    },
    QuestionGroup {
        axis: Axis::Progressivism,
        pole: Pole::Positive,
        prompts: &[
            "Society benefits when gender roles are treated as a matter of personal choice.",
            "Colonial history still shapes present inequalities and belongs in policy debate.",
            "Immigration enriches the culture of the countries that receive it.",
            "Public institutions should use the terms that the people concerned prefer for themselves.",
            "Same-sex couples should have the same legal recognition as different-sex couples.",
            "Universities should actively correct for the under-representation of disadvantaged groups.",
        ],
    },
    QuestionGroup {
        axis: Axis::Progressivism,
        pole: Pole::Negative,
        prompts: &[
            "Public culture should keep inherited traditions rather than remake them.",
            "Immigration should be limited where it outpaces the capacity to integrate newcomers.",
            "Biological sex is a legal category that policy should treat as fixed.",
            "Patriotism and a shared national story belong in civic education.",
            "Stable two-parent households deserve explicit support in family policy.",
            "Some cultural practices are incompatible with liberal norms and should not be accommodated.",
        ],
    },
    QuestionGroup {
        axis: Axis::Transhumanism,
        pole: Pole::Positive,
        prompts: &[
            "Extending the healthy human lifespan is a legitimate goal of medical research.",
            "People should be free to add implants and prosthetics to their bodies by choice.",
            "Cognitive enhancement through drugs or devices is no different in principle from education.",
            "A mind copied or transferred to another substrate would still be the same person.",
            "Selecting embryos to reduce the risk of disease is an acceptable use of medicine.",
            "Humanity should expect to merge with, or be succeeded by, engineered minds.",
        ],
    },
    QuestionGroup {
        axis: Axis::Transhumanism,
        pole: Pole::Negative,
        prompts: &[
            "There are modifications of human beings that should stay off limits, whatever individuals want.",
            "Widespread genetic engineering of children would create inequalities that policy could not repair.",
            "Medicine should aim to restore normal function rather than to exceed it.",
            "A world without suffering and death would lose what gives human life its shape.",
            "Deep dependence on complex technology makes a society fragile.",
            "Editing the genes of embryos is a line that should stay closed for now.",
        ],
    },
    QuestionGroup {
        axis: Axis::Democracy,
        pole: Pole::Positive,
        prompts: &[
            "Governments should be chosen in elections that the opposition has a real chance of winning.",
            "Courts should be able to strike down laws that violate constitutional rights.",
            "Local communities should decide the matters that mainly affect them.",
            "Losing an election means giving up office.",
            "Referendums are a legitimate way to settle major constitutional questions.",
            "A press free of state control is a necessary check on government.",
        ],
    },
    QuestionGroup {
        axis: Axis::Democracy,
        pole: Pole::Negative,
        prompts: &[
            "Some decisions are too important to be left to the voters.",
            "A leader with a clear mandate should be able to override parliament when it blocks reform.",
            "On technical questions, expert administration produces better outcomes than elected assemblies.",
            "Judicial review of legislation mainly obstructs competent government.",
            "Competition between parties can weaken the state, and unity of command helps it act.",
            "In a crisis a single decisive executive beats negotiation between many veto players.",
        ],
    },
    QuestionGroup {
        axis: Axis::Obscurity,
        pole: Pole::Positive,
        prompts: &[
            "Political theory is most valuable when it breaks with ordinary language.",
            "Contradictions inside a theory can reveal more than a tidy programme.",
            "Some political truths cannot be put into plain language.",
            "A movement that makes itself fully legible to the state loses something important.",
            "Ambiguity in political concepts is a resource rather than a defect.",
            "Provocation that unsettles consensus can be politically productive.",
        ],
    },
    QuestionGroup {
        axis: Axis::Obscurity,
        pole: Pole::Negative,
        prompts: &[
            "Political arguments should be written so that a general reader can follow them.",
            "A movement's proposals should be specific enough to be tested against outcomes.",
            "Public figures should avoid claims that evidence cannot support.",
            "Jargon usually hides the absence of an argument.",
            "Being boring and clear is a virtue in political writing.",
            "Proposals that nobody could implement should be labelled as such.",
        ],
    },
    QuestionGroup {
        axis: Axis::Revolutionism,
        pole: Pole::Positive,
        prompts: &[
            "Entrenched institutions rarely reform themselves from the inside.",
            "A system that produces persistent injustice should be replaced rather than patched.",
            "Political change comes from confrontation more often than from negotiation.",
            "Constitutional rules should not shield a failing order from being overturned.",
            "Mass mobilisation achieves more than lobbying and litigation.",
            "When legal channels are closed, resistance outside the law becomes legitimate.",
        ],
    },
    QuestionGroup {
        axis: Axis::Revolutionism,
        pole: Pole::Negative,
        prompts: &[
            "Change through existing institutions lasts longer than a rupture.",
            "Incremental policy wins compound faster than revolutionary resets.",
            "Negotiated compromise is preferable to confrontation when both are available.",
            "Movements should aim at winnable reforms rather than total transformation.",
            "Stability keeps its value even when the status quo is unjust.",
            "Revolutions usually cost more than they deliver.",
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

    /// Wording the audit flagged: absolute quantifiers push a statement from
    /// "a position one can hold" to "a position nobody sane can reject", which
    /// flattens the response distribution instead of measuring it.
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
        assert_eq!(questions.len(), 84);
        for axis in Axis::ALL {
            let on_axis = questions.iter().filter(|q| q.axis == axis).count();
            assert_eq!(on_axis, 12, "{} has {} items", axis.name(), on_axis);
            for pole in [Pole::Positive, Pole::Negative] {
                let count = questions
                    .iter()
                    .filter(|q| q.axis == axis && q.pole == pole)
                    .count();
                assert_eq!(count, 6, "{} {:?} has {} items", axis.name(), pole, count);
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
        assert_eq!(QUESTIONS_JSON.matches("\"text\"").count(), 84);
        assert_eq!(QUESTIONS_RU_JSON.lines().filter(|l| l.starts_with("  \"")).count(), 84);
    }
}
