//! One line of input and its answer, for each command of the program.

use docta_engine::{Core, Excerpt};
use serde::Deserialize;

impl Command {
    /// Asked of a Read core; the others, but `tokens`, of an Evaluate core.
    pub fn points(self) -> bool {
        matches!(self, Command::Read | Command::Scores | Command::Copies)
    }
}

#[derive(Clone, Copy, PartialEq)]
pub enum Command {
    Evaluate,
    Read,
    /// What a Read core scores each token, and what each body word would
    /// copy: the measure against Python reads them.
    Scores,
    Copies,
    Tokens,
}

#[derive(Deserialize)]
struct Text {
    /// The name the source is cited by: needed where a source is cited.
    source_id: Option<String>,
    title: String,
    body: String,
}

/// A question with its excerpts as `search()` gives them, or token ids
/// already made. `bridge` asks a Read core for the name to search next.
#[derive(Deserialize)]
#[serde(untagged)]
enum Asked {
    Ids(Vec<u32>),
    Text {
        question: String,
        excerpts: Vec<Text>,
        #[serde(default)]
        bridge: bool,
    },
}

fn excerpts(texts: &[Text]) -> Vec<Excerpt<'_>> {
    let mut out = Vec::new();
    for t in texts {
        out.push(Excerpt {
            id: t.source_id.as_deref().unwrap_or(""),
            title: &t.title,
            body: &t.body,
        });
    }
    out
}

fn pointed(core: &Core, command: Command, asked: &Asked) -> Result<String, String> {
    let Asked::Text {
        question,
        excerpts: texts,
        bridge,
    } = asked
    else {
        return Err("a Read core takes a question and its excerpts, not ids".to_string());
    };
    if texts.iter().any(|t| t.source_id.is_none()) {
        return Err("an excerpt has no source_id to cite".to_string());
    }
    let read = excerpts(texts);
    let refused = |e: docta_engine::Error| e.to_string();
    let said = match command {
        Command::Scores => {
            let ids = core.tokens(question, &read);
            serde_json::json!(core.scores(&ids, *bridge).map_err(refused)?)
        }
        Command::Copies => serde_json::json!(core.copies(question, &read).map_err(refused)?),
        _ => {
            let found = core.point(question, &read, *bridge).map_err(refused)?;
            serde_json::json!(found.map(|p| [p.text, p.source]))
        }
    };
    serde_json::to_string(&said).map_err(|e| e.to_string())
}

pub fn answer(core: &Core, command: Command, line: &str) -> Result<String, String> {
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
    if command.points() {
        return pointed(core, command, &asked);
    }
    let ids = match &asked {
        Asked::Ids(ids) => ids.clone(),
        Asked::Text {
            question,
            excerpts: texts,
            ..
        } => core.tokens(question, &excerpts(texts)),
    };
    if command == Command::Tokens {
        return serde_json::to_string(&ids).map_err(|e| e.to_string());
    }
    // Shortest text that reads back as the same f32.
    core.logit(&ids)
        .map(|logit| logit.to_string())
        .map_err(|e| e.to_string())
}
