//! The facts an unanswerable question misses, as the file writes them (JSONL
//! v6): what lets a reader tell the unanswerable cases apart, a plain
//! question whose denial alone is stated among them.

use serde_json::Value;
use std::collections::BTreeSet;
use std::path::PathBuf;
use std::process::Command;

fn generated(name: &str, extra: &[&str]) -> Vec<Value> {
    let dir: PathBuf = std::env::temp_dir().join(format!("docta-absent-{name}"));
    let _ = std::fs::remove_dir_all(&dir);
    let ok = Command::new(env!("CARGO_BIN_EXE_docta-worldgen"))
        .args(["--seed", "11", "--worlds", "40", "--split-ratio", "1,0,0,0"])
        .arg("--out")
        .arg(&dir)
        .args(extra)
        .status()
        .expect("worldgen runs")
        .success();
    assert!(ok);
    let text = std::fs::read_to_string(dir.join("train.jsonl")).expect("train.jsonl");
    text.lines()
        .map(|l| serde_json::from_str(l).expect("valid JSON"))
        .collect()
}

fn ids(value: &Value) -> BTreeSet<(String, String)> {
    let world = value["world_id"].as_str().expect("world_id").to_string();
    let list = value["facts"].as_array().expect("facts");
    let id = |f: &Value| f.as_str().or(f["id"].as_str()).expect("id").to_string();
    list.iter().map(|f| (world.clone(), id(f))).collect()
}

fn of_type<'a>(lines: &'a [Value], kind: &'a str) -> impl Iterator<Item = &'a Value> {
    lines.iter().filter(move |v| v["type"] == kind)
}

#[test]
fn an_unanswerable_question_names_every_fact_it_rests_on_that_no_source_states() {
    for extra in [&[][..], &["--negation-weight", "0.5"][..]] {
        let lines = generated(&format!("named-{}", extra.len()), extra);
        let known: BTreeSet<_> = of_type(&lines, "world").flat_map(ids).collect();
        let stated: BTreeSet<_> = of_type(&lines, "source").flat_map(ids).collect();
        let (mut named, mut two) = (0, 0);
        for q in of_type(&lines, "question") {
            let world = q["world_id"].as_str().expect("world_id").to_string();
            let absent = q["absent_facts"].as_array().expect("absent_facts");
            let plain = q["answerable"] == false && q["trap"].is_null();
            assert_eq!(absent.is_empty(), !plain, "{q}");
            for fact in absent {
                let key = (world.clone(), fact.as_str().expect("an id").to_string());
                assert!(known.contains(&key) && !stated.contains(&key), "{q}");
            }
            // `missing` joins what it describes with " or ": one per fact.
            let described = q["missing"].as_str().map(|m| m.matches(" or ").count() + 1);
            assert_eq!(
                described.filter(|_| plain),
                Some(absent.len()).filter(|_| plain)
            );
            named += usize::from(plain);
            two += usize::from(absent.len() == 2);
        }
        assert!(named > 50 && two > 3, "{named} {two}");
    }
}
