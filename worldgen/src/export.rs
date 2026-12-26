//! The seen phrasings as one JSON file, for the orchestrator's rules.
//!
//! The rules must know exactly what a core trained on train sees, never the
//! phrasings held out for val or ood. A hand copy could not follow the
//! combinatorial grammar, so worldgen writes the file and a test keeps the committed copy
//! (orchestrator/src/docta_orchestrator/models/templates_seen.json) in step.

use crate::grammar::seen_sentences;
use crate::model::Pred;
use crate::split::Wording;
use crate::templates::{comparison_phrasings, link_phrasings, question_phrasings};
use serde_json::{Map, Value, json};

/// Every seen phrasing, keyed by kind then predicate; keys sort, so the
/// output is byte-stable.
pub fn seen_templates_json() -> String {
    let mut sentences = Map::new();
    let mut questions = Map::new();
    let mut more = Map::new();
    let mut comparisons = Map::new();
    let mut more_comparisons = Map::new();
    let mut links = Map::new();
    for pred in Pred::ALL {
        let key = pred.as_str().to_string();
        sentences.insert(key.clone(), json!(seen_sentences(pred)));
        questions.insert(key.clone(), json!(question_phrasings(pred).seen));
        // Apart from "questions", with the "What" form first where there is
        // one (crate::what_names): see "more_questions" below.
        let mut added: Vec<String> = crate::what_names::form(pred)
            .into_iter()
            .chain(crate::more_questions::forms(pred).iter().copied())
            .map(str::to_string)
            .collect();
        // Last, so the lists a recipe without them reads keep their order.
        added.extend(crate::noun_questions::forms(pred));
        more.insert(key.clone(), json!(added));
        if let Some(c) = comparison_phrasings(pred) {
            comparisons.insert(key.clone(), json!(c.seen));
        }
        if let Some(three) = crate::more_comparisons::forms(pred) {
            more_comparisons.insert(key.clone(), json!(three));
        }
        if let Some(l) = link_phrasings(pred) {
            links.insert(key, json!(l.seen));
        }
    }
    let (denying, denied) = negated();
    let all = json!({
        "sentences": Value::Object(sentences),
        "questions": Value::Object(questions),
        // Apart from "questions": the real-text and delexicalised builders
        // draw their seen questions there, and a recipe may not ask these
        // (crate::what_names, crate::more_questions). A rule reads both.
        "more_questions": Value::Object(more),
        "comparisons": Value::Object(comparisons),
        // Apart from "comparisons", as "more_questions" is from "questions"
        // (crate::more_comparisons).
        "more_comparisons": Value::Object(more_comparisons),
        "chain_links": Value::Object(links),
        // Apart from "sentences" and "questions": a rule that read a denial
        // as a statement would take what is denied for what is so. Only the
        // rule that knows "not" reads these (docs/design-negation.md).
        "negated_sentences": Value::Object(denying),
        "negated_questions": Value::Object(denied),
        // A rule reads a question past a seen lead and a seen close, never
        // past val's or ood's own (crate::question_forms).
        "question_leads": json!(crate::question_forms::LEADS),
        "question_closes": json!(crate::question_forms::CLOSES),
        // Copies and titles write these words too: never names either.
        "attributions": json!(crate::liars::ATTRIBUTIONS),
        // A rule reads past an opener (crate::openers), as past a mention.
        "openers": json!(crate::openers::OPENERS),
        // A rule reads past a hedge to the number (crate::hedges).
        "hedges": json!(crate::hedges::HEDGES),
        // A rule reads a seen date as its year (crate::dates); a month is
        // never a name.
        "months": json!(crate::dates::MONTHS),
        "dates": json!(crate::dates::forms_of(Wording::Seen)),
        // Apart from "questions": these ask a date's day or month, not the
        // value a rule reads for the predicate (crate::date_parts).
        "date_part_questions": json!(crate::date_parts::forms()),
        "titles": json!(crate::templates::titles("{s}")),
        // A rule reads past a seen mention, never past a held-out one.
        "mentions": json!({
            "before": crate::mentions::wordings(Wording::Seen).before,
            "after": crate::mentions::wordings(Wording::Seen).after,
        }),
    });
    serde_json::to_string_pretty(&all).expect("plain strings serialise") + "\n"
}

/// The seen forms that deny a link and those that ask what is denied, by
/// relation: only a link has them (crate::negated_clauses).
fn negated() -> (Map<String, Value>, Map<String, Value>) {
    let (mut sentences, mut questions) = (Map::new(), Map::new());
    for pred in Pred::ALL {
        let key = pred.as_str().to_string();
        if let Some(clauses) = crate::negated_clauses::clauses(pred) {
            sentences.insert(key.clone(), json!(clauses.seen));
        }
        if let Some(asked) = crate::negated_clauses::questions(pred) {
            questions.insert(key, json!(asked.seen));
        }
    }
    (sentences, questions)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    const COMMITTED: &str = "../orchestrator/src/docta_orchestrator/models/templates_seen.json";

    #[test]
    fn the_committed_copy_is_what_worldgen_writes() {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(COMMITTED);
        let committed = std::fs::read_to_string(&path).unwrap_or_default();
        assert!(
            committed == seen_templates_json(),
            "run `just templates` to refresh {COMMITTED}"
        );
    }

    #[test]
    fn the_seen_denying_forms_are_exported() {
        // The rule that knows "not" reads what a core trained on train sees,
        // like every other rule (docs/design-negation.md).
        let all: serde_json::Value = serde_json::from_str(&seen_templates_json()).unwrap();
        let (mut sentences, mut questions) = (0, 0);
        for pred in crate::model::Pred::ALL {
            let key = pred.as_str();
            let Some(clauses) = crate::negated_clauses::clauses(pred) else {
                assert!(all["negated_sentences"].get(key).is_none(), "{key}");
                continue;
            };
            let asked = crate::negated_clauses::questions(pred).expect("a link is asked");
            assert_eq!(all["negated_sentences"][key], json!(clauses.seen));
            assert_eq!(all["negated_questions"][key], json!(asked.seen));
            sentences += clauses.seen.len();
            questions += asked.seen.len();
        }
        assert!(
            sentences >= 12 && questions >= 12,
            "{sentences} {questions}"
        );
    }

    #[test]
    fn no_held_out_denying_form_is_exported() {
        let json = seen_templates_json();
        for pred in crate::model::Pred::ALL {
            let clauses = crate::negated_clauses::clauses(pred);
            let asked = crate::negated_clauses::questions(pred);
            for forms in [clauses, asked].into_iter().flatten() {
                for held in [forms.held_out, forms.val_held] {
                    assert!(!json.contains(&format!("\"{held}\"")), "{held}");
                }
            }
        }
    }

    #[test]
    fn no_held_out_phrasing_is_exported() {
        let json = seen_templates_json();
        for pred in crate::model::Pred::ALL {
            for held in crate::grammar::sentence_phrasings(pred).held_out {
                assert!(!json.contains(&format!("\"{held}\"")), "{held}");
            }
            assert!(!json.contains(crate::templates::question_phrasings(pred).held_out));
        }
    }
}
