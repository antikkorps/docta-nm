//! `docta-engine evaluate CORE`: each line of standard input, a question with
//! its excerpts (or token ids already made), gives one logit on standard
//! output. `docta-engine read CORE` gives what a Read core copies where it
//! points, with its source (`scores` and `copies` show what is behind it).
//! `docta-engine tokens CORE` gives the ids the core would read.
//! The run stops at the first line it cannot answer, with that line's number.

use std::io::{self, BufRead, Write};
use std::process::ExitCode;

use docta_engine::{Core, JUDGES, POINTS};

mod ask;

use ask::{Command, answer};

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

fn run(path: &str, command: Command) -> Result<(), String> {
    let core = core(path)?;
    // Said before any line is read, as Python refuses the core when it loads.
    if command != Command::Tokens && command.points() != core.points() {
        let why = if core.points() { POINTS } else { JUDGES };
        return Err(format!("{path}: {why}"));
    }
    let (mut input, mut out) = (io::stdin().lock(), io::stdout().lock());
    let mut at = 0;
    loop {
        at += 1;
        let read = line(&mut input, LONGEST_LINE).map_err(|why| format!("line {at}: {why}"))?;
        let Some(text) = read else {
            return Ok(());
        };
        let said =
            answer(&core, command, text.trim_end()).map_err(|why| format!("line {at}: {why}"))?;
        writeln!(out, "{said}").map_err(|e| e.to_string())?;
    }
}

const USAGE: &str = "usage: docta-engine evaluate|read|tokens|scores|copies CORE < QUESTIONS";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (command, path) = match args.iter().map(String::as_str).collect::<Vec<_>>()[..] {
        ["evaluate", path] => (Command::Evaluate, path),
        ["read", path] => (Command::Read, path),
        ["scores", path] => (Command::Scores, path),
        ["copies", path] => (Command::Copies, path),
        ["tokens", path] => (Command::Tokens, path),
        _ => {
            eprintln!("{USAGE}");
            return ExitCode::from(2);
        }
    };
    match run(path, command) {
        Ok(()) => ExitCode::SUCCESS,
        Err(why) => {
            eprintln!("docta-engine: {why}");
            ExitCode::FAILURE
        }
    }
}
