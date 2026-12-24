//! `docta-engine evaluate CORE`: one line of token ids (a JSON array) read
//! on standard input gives one logit on standard output.

use std::io::{self, BufRead, Write};
use std::process::ExitCode;

use docta_engine::Core;

fn answer(core: &Core, line: &str) -> Result<f32, String> {
    let ids: Vec<u32> = serde_json::from_str(line).map_err(|e| format!("not token ids: {e}"))?;
    core.logit(&ids).map_err(|e| e.to_string())
}

fn run(path: &str) -> Result<(), String> {
    let bytes = std::fs::read(path).map_err(|e| format!("{path}: {e}"))?;
    let core = Core::read(&bytes).map_err(|e| format!("{path}: {e}"))?;
    let mut out = io::stdout().lock();
    for (at, line) in io::stdin().lock().lines().enumerate() {
        let line = line.map_err(|e| e.to_string())?;
        let logit = answer(&core, &line).map_err(|why| format!("line {}: {why}", at + 1))?;
        // Shortest text that reads back as the same f32.
        writeln!(out, "{logit}").map_err(|e| e.to_string())?;
    }
    Ok(())
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [command, path] = args.as_slice() else {
        eprintln!("usage: docta-engine evaluate CORE < IDS");
        return ExitCode::from(2);
    };
    if command != "evaluate" {
        eprintln!("usage: docta-engine evaluate CORE < IDS");
        return ExitCode::from(2);
    }
    match run(path) {
        Ok(()) => ExitCode::SUCCESS,
        Err(why) => {
            eprintln!("docta-engine: {why}");
            ExitCode::FAILURE
        }
    }
}
