//! `docta-engine evaluate CORE`: one line of token ids (a JSON array) read
//! on standard input gives one logit on standard output.

use std::io::{self, BufRead, Write};
use std::process::ExitCode;

use docta_engine::Core;

fn answer(core: &Core, line: &str) -> Result<f32, String> {
    let ids: Vec<u32> = serde_json::from_str(line).map_err(|e| format!("not token ids: {e}"))?;
    core.logit(&ids).map_err(|e| e.to_string())
}

/// A core we train weighs a few megabytes: a file far beyond that is not
/// one, and is refused before it is read into memory.
const LARGEST_CORE: u64 = 1 << 30;

fn core(path: &str) -> Result<Core, String> {
    let size = std::fs::metadata(path)
        .map_err(|e| format!("{path}: {e}"))?
        .len();
    if size > LARGEST_CORE {
        return Err(format!("{path}: {size} bytes, too large to be a core"));
    }
    let bytes = std::fs::read(path).map_err(|e| format!("{path}: {e}"))?;
    Core::read(&bytes).map_err(|e| format!("{path}: {e}"))
}

/// The next line, refused past `most` bytes: a line is never read whole
/// before its length is known to be one the core could take.
fn line(input: &mut impl BufRead, most: u64) -> Result<Option<String>, String> {
    let mut text = String::new();
    let mut limited = io::Read::take(&mut *input, most + 1);
    let read = limited.read_line(&mut text).map_err(|e| e.to_string())?;
    match read {
        0 => Ok(None),
        n if n as u64 > most && !text.ends_with('\n') => Err(format!("longer than {most} bytes")),
        _ => Ok(Some(text)),
    }
}

fn run(path: &str) -> Result<(), String> {
    let core = core(path)?;
    // An id takes at most ten digits, a comma and a space.
    let most = core.config.max_len as u64 * 12 + 2;
    let (mut input, mut out) = (io::stdin().lock(), io::stdout().lock());
    let mut at = 0;
    loop {
        at += 1;
        let Some(text) = line(&mut input, most).map_err(|why| format!("line {at}: {why}"))? else {
            return Ok(());
        };
        let logit = answer(&core, text.trim_end()).map_err(|why| format!("line {at}: {why}"))?;
        // Shortest text that reads back as the same f32.
        writeln!(out, "{logit}").map_err(|e| e.to_string())?;
    }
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
