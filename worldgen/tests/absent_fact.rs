//! The fact an unanswerable question misses, as the file writes it (JSONL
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
fn an_unanswerable_question_names_a_fact_of_its_world_no_source_states() {
    for extra in [&[][..], &["--negation-weight", "0.5"][..]] {
        let lines = generated(&format!("named-{}", extra.len()), extra);
        let known: BTreeSet<_> = of_type(&lines, "world").flat_map(ids).collect();
        let stated: BTreeSet<_> = of_type(&lines, "source").flat_map(ids).collect();
        let mut named = 0;
        for q in of_type(&lines, "question") {
            let world = q["world_id"].as_str().expect("world_id").to_string();
            let Some(fact) = q["absent_fact"].as_str() else {
                assert!(q["absent_fact"].is_null(), "{q}");
                assert!(q["answerable"] == true || !q["trap"].is_null(), "{q}");
                continue;
            };
            let key = (world, fact.to_string());
            assert!(q["answerable"] == false, "{q}");
            assert!(known.contains(&key) && !stated.contains(&key), "{q}");
            named += 1;
        }
        assert!(named > 50, "{named}");
    }
}
