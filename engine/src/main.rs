//! `docta-engine evaluate CORE`: each line of standard input, a question with
//! its excerpts (or token ids already made), gives one logit on standard
//! output. `docta-engine tokens CORE` gives the ids the core would read.
//! The run stops at the first line it cannot answer, with that line's number.

use std::io::{self, BufRead, Write};
use std::process::ExitCode;

use docta_engine::{Core, Excerpt};
use serde::Deserialize;

#[derive(Deserialize)]
struct Text {
    title: String,
    body: String,
}

/// One line of input: a question with its excerpts as `search()` gives
/// them, or token ids already made.
#[derive(Deserialize)]
#[serde(untagged)]
enum Asked {
    Ids(Vec<u32>),
    Text {
        question: String,
        excerpts: Vec<Text>,
    },
}

fn answer(core: &Core, tokens: bool, line: &str) -> Result<String, String> {
    // The line is already numbered: the parser's own "at line 1" is left out.
    let why = |e: serde_json::Error| {
        e.to_string()
            .split(" at line ")
            .next()
            .unwrap_or("")
            .to_string()
    };
    let asked: Asked =
        serde_json::from_str(line).map_err(|e| format!("not a question: {}", why(e)))?;
    let ids = match asked {
        Asked::Ids(ids) => ids,
        Asked::Text { question, excerpts } => {
            let texts = excerpts.iter().map(|t| Excerpt {
                title: &t.title,
                body: &t.body,
            });
            core.tokens(&question, &texts.collect::<Vec<_>>())
        }
    };
    if tokens {
        return serde_json::to_string(&ids).map_err(|e| e.to_string());
    }
    // Shortest text that reads back as the same f32.
    core.logit(&ids)
        .map(|logit| logit.to_string())
        .map_err(|e| e.to_string())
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
/// before its length is known to be one the core could take. Read as bytes,
/// so a cut inside a character is reported as a long line, not as bad text.
fn line(input: &mut impl BufRead, most: u64) -> Result<Option<String>, String> {
    let mut bytes = Vec::new();
    let mut limited = io::Read::take(&mut *input, most + 1);
    let read = limited
        .read_until(b'\n', &mut bytes)
        .map_err(|e| e.to_string())?;
    if read == 0 {
        return Ok(None);
    }
    if read as u64 > most && bytes.last() != Some(&b'\n') {
        return Err(format!("longer than {most} bytes"));
    }
    String::from_utf8(bytes)
        .map(Some)
        .map_err(|_| "not UTF-8 text".to_string())
}

/// A question with five excerpts is a few kilobytes; a megabyte is far
/// beyond any the core could read, and bounds what one line may take.
const LONGEST_LINE: u64 = 1 << 20;

fn run(path: &str, tokens: bool) -> Result<(), String> {
    let core = core(path)?;
    let (mut input, mut out) = (io::stdin().lock(), io::stdout().lock());
    let mut at = 0;
    loop {
        at += 1;
        let read = line(&mut input, LONGEST_LINE).map_err(|why| format!("line {at}: {why}"))?;
        let Some(text) = read else {
            return Ok(());
        };
        let said =
            answer(&core, tokens, text.trim_end()).map_err(|why| format!("line {at}: {why}"))?;
        writeln!(out, "{said}").map_err(|e| e.to_string())?;
    }
}

const USAGE: &str = "usage: docta-engine evaluate|tokens CORE < QUESTIONS";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (tokens, path) = match args.iter().map(String::as_str).collect::<Vec<_>>()[..] {
        ["evaluate", path] => (false, path),
        ["tokens", path] => (true, path),
        _ => {
            eprintln!("{USAGE}");
            return ExitCode::from(2);
        }
    };
    match run(path, tokens) {
        Ok(()) => ExitCode::SUCCESS,
        Err(why) => {
            eprintln!("docta-engine: {why}");
            ExitCode::FAILURE
        }
    }
}
