//! The engine against PyTorch, number by number, on a tiny core of random
//! weights (`experiments/rust-forward/fixture.py` wrote both files).

use docta_engine::{Core, Excerpt};

const CORE: &[u8] = include_bytes!("fixtures/tiny.core");
const ASKED: &str = include_str!("fixtures/tiny.jsonl");
// No overlap flag, no local head, wider heads, one layer.
const PLAIN: &[u8] = include_bytes!("fixtures/plain.core");
const PLAIN_ASKED: &str = include_str!("fixtures/plain.jsonl");

fn asked(lines: &str) -> Vec<(Vec<u32>, f32)> {
    let line = |text: &str| {
        let row: serde_json::Value = serde_json::from_str(text).unwrap();
        let ids = row["ids"]
            .as_array()
            .unwrap()
            .iter()
            .map(|id| id.as_u64().unwrap() as u32);
        (ids.collect(), row["logit"].as_f64().unwrap() as f32)
    };
    lines.lines().map(line).collect()
}

#[test]
fn the_engine_gives_pytorch_s_logit_on_every_sequence() {
    for (file, lines) in [(CORE, ASKED), (PLAIN, PLAIN_ASKED)] {
        let core = Core::read(file).unwrap();
        let rows = asked(lines);
        // Six odd shapes, one of full length, forty drawn.
        assert_eq!(rows.len(), 47);
        assert_eq!(rows[6].0.len(), core.config.max_len);
        for (ids, expected) in rows {
            let got = core.logit(&ids).unwrap();
            assert!(
                (got - expected).abs() < 1e-5,
                "{ids:?}: {got} for {expected}"
            );
        }
    }
}

fn refusal(result: Result<f32, docta_engine::Error>) -> String {
    result.unwrap_err().to_string()
}

#[test]
fn a_sequence_the_core_cannot_read_is_refused() {
    let core = Core::read(CORE).unwrap();
    assert!(refusal(core.logit(&[])).contains("0 tokens, the core reads 1 to 64"));
    assert!(refusal(core.logit(&[1; 65])).contains("65 tokens"));
    assert!(refusal(core.logit(&[1, 40])).contains("token 40 is not in its vocabulary"));
    assert!(core.logit(&[1; 64]).is_ok() && core.logit(&[1, 37]).is_ok());
}

#[test]
fn a_file_that_is_not_a_whole_core_is_refused() {
    let read = |bytes: &[u8]| Core::read(bytes).err().unwrap().to_string();
    assert!(read(b"no line end").contains("no header line"));
    assert!(read(&CORE[..CORE.len() - 1]).contains("cut short"));
    assert!(read(&[CORE, &[0u8; 4]].concat()).contains("4 bytes after the last tensor"));
    let other = String::from_utf8_lossy(CORE).replacen("docta-core-v2", "docta-core-v9", 1);
    assert!(read(other.as_bytes()).contains("docta-core-v9 evaluate, not docta-core-v2"));
}

#[derive(serde::Deserialize)]
struct Text {
    title: String,
    body: String,
}

#[derive(serde::Deserialize)]
struct Case {
    question: String,
    excerpts: Vec<Text>,
    ids: Vec<u32>,
    logit: f32,
}

/// How many of the file's cases hold more excerpts than the core reads,
/// after checking each one's ids and logit.
fn asked_as_text(file: &[u8], lines: &str) -> usize {
    let core = Core::read(file).unwrap();
    let mut cut = 0;
    for case in lines
        .lines()
        .map(|l| serde_json::from_str::<Case>(l).unwrap())
    {
        let texts = case.excerpts.iter();
        let excerpts: Vec<_> = texts
            .map(|t| Excerpt {
                id: "",
                title: &t.title,
                body: &t.body,
            })
            .collect();
        assert_eq!(
            core.tokens(&case.question, &excerpts),
            case.ids,
            "{:?}",
            case.question
        );
        let got = core.enough(&case.question, &excerpts).unwrap();
        assert!(
            (got - case.logit).abs() < 1e-5,
            "{:?}: {got}",
            case.question
        );
        let read = case.ids.iter().filter(|&&id| id == 5).count();
        cut += usize::from(read < excerpts.len());
    }
    cut
}

/// From text to the logit: the tokens of the excerpts that fit whole, then
/// the pass, against Python's ids and PyTorch's logit.
#[test]
fn a_question_asked_as_text_gets_python_s_ids_and_pytorch_s_logit() {
    assert!(asked_as_text(CORE, include_str!("fixtures/tiny-text.jsonl")) > 0);
    assert!(asked_as_text(PLAIN, include_str!("fixtures/plain-text.jsonl")) > 0);
}
