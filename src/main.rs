mod assessment;
mod axis;
mod card;
mod ideas;
mod vectors;

use crate::ideas::{assess, closest};
use assessment::{all_questions, Question};
use axis::Axis;
use rand::seq::SliceRandom;
use std::io::{self, Write};

/// Fewer answered items than this and an axis coordinate is mostly noise:
/// with 12 items per axis, three answers (even unanimous ones) cannot be
/// told apart from a coin flip.
const LOW_CONFIDENCE_ITEMS: usize = 4;

fn euclidean_distance_sq(a: &[f64; Axis::ALL.len()], b: &[f64; Axis::ALL.len()]) -> f64 {
    a.iter()
        .zip(b.iter())
        .map(|(x, y)| (x - y).powi(2))
        .sum::<f64>()
}

fn cosine_similarity(a: &[f64; Axis::ALL.len()], b: &[f64; Axis::ALL.len()]) -> f64 {
    let dot = a.iter().zip(b.iter()).map(|(x, y)| x * y).sum::<f64>();
    let norm_a = a.iter().map(|x| x * x).sum::<f64>().sqrt();
    let norm_b = b.iter().map(|x| x * x).sum::<f64>().sqrt();
    let denominator = norm_a * norm_b;
    if denominator == 0.0 { 0.0 } else { dot / denominator }
}

/// Distance between the two farthest corners of the [-1, 1]^n profile space.
fn max_distance() -> f64 {
    2.0 * (Axis::ALL.len() as f64).sqrt()
}

/// 1.0 for identical profiles, 0.0 for the opposite corners of the space.
/// Straight-line distance in the profile space, normalised by its diameter.
fn agreement(a: &[f64; Axis::ALL.len()], b: &[f64; Axis::ALL.len()]) -> f64 {
    (1.0 - euclidean_distance_sq(a, b).sqrt() / max_distance()).clamp(0.0, 1.0)
}

fn agreement_percentage(score: f64) -> f64 {
    (score * 100.0).round().clamp(0.0, 100.0)
}

fn top_figures(vector: &[f64; Axis::ALL.len()], n: usize) -> Vec<(&'static vectors::Figure, f64)> {
    let mut figures: Vec<_> = vectors::FIGURES
        .iter()
        .map(|fig| {
            let score = agreement(&fig.vector, vector);
            let heading = cosine_similarity(&fig.vector, vector);
            (fig, score, heading)
        })
        .collect();
    figures.sort_by(|a, b| {
        b.1.partial_cmp(&a.1)
            .unwrap()
            .then_with(|| b.2.partial_cmp(&a.2).unwrap())
            .then_with(|| a.0.name.cmp(b.0.name))
    });
    figures
        .into_iter()
        .take(n)
        .map(|(fig, score, _)| (fig, agreement_percentage(score)))
        .collect()
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if matches!(args.as_slice(), [flag] if flag == "-h" || flag == "--help") {
        print_usage();
        return;
    }

    let (vector, answered) = match parse_vector_args(&args) {
        Ok(Some(vector)) => (vector, None),
        Ok(None) => {
            let profile = run_questionnaire();
            (profile.vector, Some(profile.answered))
        }
        Err(error) => {
            eprintln!("{error}");
            print_usage();
            std::process::exit(2);
        }
    };
    let id = rand::random::<u32>();

    println!("\nResults:");
    let coordinates = vector
        .iter()
        .map(|value| format!("{value:+.2}"))
        .collect::<Vec<_>>()
        .join(", ");
    println!("Profile {id}\n[{coordinates}]");
    for axis in Axis::ALL {
        let score = vector[axis.index()];
        let pole = if score > 0.0 {
            axis.positive_pole()
        } else if score < 0.0 {
            axis.negative_pole()
        } else {
            "balanced"
        };
        let mut line = format!("{}: {score:+.2} ({pole})", axis.name());
        if let Some(answered) = answered {
            let count = answered[axis.index()];
            if count < LOW_CONFIDENCE_ITEMS {
                line.push_str(&format!("  [low confidence: {count}/12 answered]"));
            }
        }
        println!("{line}");
    }
    // A label computed from a handful of answers is not worth showing without a
    // caveat: one answer can move a coordinate by 0.17, which is wider than most
    // of the thresholds in the idea table.
    if let Some(answered) = answered {
        let thin = answered.iter().filter(|&&count| count < LOW_CONFIDENCE_ITEMS).count();
        if thin > 0 {
            let total: usize = answered.iter().sum();
            println!(
                "\n[labels below are unreliable: {thin} of {} axes have fewer than \
                 {LOW_CONFIDENCE_ITEMS} answers, {total}/{} items answered]",
                Axis::ALL.len(),
                all_questions().len(),
            );
        }
    }

    let matched_ideas = assess(&vector);
    let mut matched_names: Vec<&str> = matched_ideas.iter().map(|(name, _)| *name).collect();
    let fallback = if matched_ideas.is_empty() { closest(&vector) } else { Vec::new() };
    if matched_names.is_empty() {
        matched_names = fallback.iter().map(|(idea, _)| idea.name).collect();
    }

    println!("\nClosest labels:");
    if !fallback.is_empty() {
        println!("- no exact intersection, nearest labels instead");
    }
    for (idea, distance) in &fallback {
        println!("- ~{} (gap {distance:.2})", idea.name);
    }
    for (name, clearance) in &matched_ideas {
        println!("- {name} (clearance {clearance:+.2})");
    }

    let top_5 = top_figures(&vector, 5);
    println!("\nTop 5 closest figures:");
    for (i, (fig, similarity)) in top_5.iter().enumerate() {
        println!("{}. {} ({:.0}%)", i + 1, fig.name, similarity);
    }

    match card::render(&format!("№ {id}"), &vector, &matched_names, &top_5) {
        Ok(path) => println!("\nResult card saved to {}", path.display()),
        Err(error) => eprintln!("Could not render result card: {error}"),
    }
}

struct Profile {
    vector: [f64; Axis::ALL.len()],
    answered: [usize; Axis::ALL.len()],
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Answer {
    /// Agreement weight in [-1, 1] before the pole is applied.
    Weight(f64),
    Skip,
}

fn run_questionnaire() -> Profile {
    let mut questions = all_questions();
    questions.shuffle(&mut rand::rng());

    let mut scores = [0.0_f64; Axis::ALL.len()];
    let mut answered = [0_usize; Axis::ALL.len()];

    println!("Answer on a five-point scale, keys 1-5:");
    println!("  1 yes   2 lean yes   3 neutral   4 lean no   5 no");
    println!("y/n/x also work. Enter s to skip a question (it is not counted).");

    'questions: for (index, question) in questions.iter().enumerate() {
        loop {
            print!(
                "\nQuestion {}/{}: {}\n[1/2/3/4/5, s] > ",
                index + 1,
                questions.len(),
                question.text
            );
            if io::stdout().flush().is_err() {
                eprintln!("Could not write the question prompt.");
                std::process::exit(1);
            }

            let mut input = String::new();
            match io::stdin().read_line(&mut input) {
                Ok(0) => {
                    println!("\nInput closed. Showing partial results.");
                    break 'questions;
                }
                Ok(_) => match parse_answer(&input) {
                    Some(Answer::Skip) => {
                        println!("Skipped (not counted on any axis).");
                        break;
                    }
                    Some(Answer::Weight(weight)) => {
                        let axis_index = question.axis.index();
                        scores[axis_index] += score_for(*question, weight);
                        answered[axis_index] += 1;
                        break;
                    }
                    None => {
                        println!("Enter 1-5, y, n, x, or s to skip.")
                    }
                },
                Err(error) => {
                    eprintln!("Could not read your answer: {error}");
                    std::process::exit(1);
                }
            }
        }
    }

    Profile {
        vector: std::array::from_fn(|index| normalize_score(scores[index], answered[index])),
        answered,
    }
}

fn parse_vector_args(args: &[String]) -> Result<Option<[f64; Axis::ALL.len()]>, String> {
    if args.is_empty() {
        return Ok(None);
    }
    if args[0] != "--vector" {
        return Err(format!("Unknown argument: {}", args[0]));
    }
    if args.len() != Axis::ALL.len() + 1 {
        return Err(format!(
            "--vector requires exactly {} coordinates",
            Axis::ALL.len()
        ));
    }

    let mut vector = [0.0; Axis::ALL.len()];
    for (index, value) in args[1..].iter().enumerate() {
        let coordinate = value
            .parse::<f64>()
            .map_err(|_| format!("Coordinate {} is not a number: {value}", index + 1))?;
        if !coordinate.is_finite() || !(-1.0..=1.0).contains(&coordinate) {
            return Err(format!(
                "Coordinate {} must be finite and between -1 and 1: {value}",
                index + 1
            ));
        }
        vector[index] = coordinate;
    }
    Ok(Some(vector))
}

fn print_usage() {
    let coords: Vec<String> = Axis::ALL
        .iter()
        .map(|axis| format!("<{}>", axis.name().to_lowercase()))
        .collect();
    println!("Usage: postspace [--vector {}]", coords.join(" "));
    println!("Without arguments, start the interactive quiz. Use --help for this message.");
}

fn parse_answer(input: &str) -> Option<Answer> {
    match input.trim().to_ascii_lowercase().as_str() {
        "1" | "+" | "y" | "yes" => Some(Answer::Weight(1.0)),
        "2" | "half" | "0.5" => Some(Answer::Weight(0.5)),
        "3" | "." | "x" | "neutral" | "0" => Some(Answer::Weight(0.0)),
        "4" | "-half" | "-0.5" => Some(Answer::Weight(-0.5)),
        "5" | "-" | "n" | "no" | "-1" => Some(Answer::Weight(-1.0)),
        "s" | "skip" => Some(Answer::Skip),
        _ => None,
    }
}

fn score_for(question: Question, response: f64) -> f64 {
    response * question.pole.multiplier()
}

fn normalize_score(score: f64, answered: usize) -> f64 {
    if answered == 0 {
        0.0
    } else {
        (score / answered as f64).clamp(-1.0, 1.0)
    }
}

#[cfg(test)]
mod tests {
    use super::{normalize_score, parse_answer, parse_vector_args, score_for, Answer};
    use crate::assessment::{all_questions, Pole, Question};
    use crate::axis::Axis;

    fn close(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-9
    }

    #[test]
    fn parses_all_supported_answers() {
        assert_eq!(parse_answer("+"), Some(Answer::Weight(1.0)));
        assert_eq!(parse_answer("Y"), Some(Answer::Weight(1.0)));
        assert_eq!(parse_answer("1"), Some(Answer::Weight(1.0)));
        assert_eq!(parse_answer("half"), Some(Answer::Weight(0.5)));
        assert_eq!(parse_answer("0.5"), Some(Answer::Weight(0.5)));
        assert_eq!(parse_answer("2"), Some(Answer::Weight(0.5)));
        assert_eq!(parse_answer("3"), Some(Answer::Weight(0.0)));
        assert_eq!(parse_answer("4"), Some(Answer::Weight(-0.5)));
        assert_eq!(parse_answer("5"), Some(Answer::Weight(-1.0)));
        assert_eq!(parse_answer("x"), Some(Answer::Weight(0.0)));
        assert_eq!(parse_answer("0"), Some(Answer::Weight(0.0)));
        assert_eq!(parse_answer("-half"), Some(Answer::Weight(-0.5)));
        assert_eq!(parse_answer("-0.5"), Some(Answer::Weight(-0.5)));
        assert_eq!(parse_answer("-"), Some(Answer::Weight(-1.0)));
        assert_eq!(parse_answer("n"), Some(Answer::Weight(-1.0)));
        assert_eq!(parse_answer("-1"), Some(Answer::Weight(-1.0)));
        assert_eq!(parse_answer("s"), Some(Answer::Skip));
        assert_eq!(parse_answer("SKIP"), Some(Answer::Skip));
        assert_eq!(parse_answer("maybe"), None);
    }

    #[test]
    fn answers_score_toward_the_question_pole() {
        let question = Question {
            text: "",
            axis: Axis::Economy,
            pole: Pole::Negative,
        };

        assert!(close(score_for(question, 1.0), -1.0));
        assert!(close(score_for(question, 0.5), -0.5));
        assert!(close(score_for(question, 0.0), 0.0));
        assert!(close(score_for(question, -0.5), 0.5));
        assert!(close(score_for(question, -1.0), 1.0));
    }

    #[test]
    fn question_bank_has_eighty_questions() {
        assert_eq!(all_questions().len(), 80);
    }

    #[test]
    fn normalizes_scores_to_the_unit_interval() {
        assert!(close(normalize_score(8.0, 8), 1.0));
        assert!(close(normalize_score(-8.0, 8), -1.0));
        assert!(close(normalize_score(2.0, 4), 0.5));
        assert!(close(normalize_score(1.5, 3), 0.5));
        assert!(close(normalize_score(0.0, 0), 0.0));
    }

    #[test]
    fn parses_vector_arguments_and_rejects_invalid_coordinates() {
        let args = ["--vector", "0.2", "-0.4", "0.8", "-1", "0.5"].map(String::from);
        assert_eq!(
            parse_vector_args(&args),
            Ok(Some([0.2, -0.4, 0.8, -1.0, 0.5]))
        );
        assert_eq!(parse_vector_args(&[]), Ok(None));

        let out_of_range = ["--vector", "0", "0", "1.1", "0", "0"].map(String::from);
        assert!(parse_vector_args(&out_of_range).is_err());

        let wrong_count = ["--vector", "0", "0"].map(String::from);
        assert!(parse_vector_args(&wrong_count).is_err());
    }
}
