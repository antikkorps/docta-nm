//! A core's file: one line of JSON, then every value as a little-endian f32.

use std::collections::BTreeMap;
use std::fmt;

use serde::Deserialize;

pub const FORMAT: &str = "docta-core-v1";

#[derive(Debug)]
pub enum Error {
    /// The file is not one this engine reads: what is wrong with it.
    Format(String),
    /// A sequence the core cannot read: empty, too long, or an unknown id.
    Input(String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Format(why) => write!(f, "not a core this engine reads: {why}"),
            Error::Input(why) => write!(f, "the core cannot read this: {why}"),
        }
    }
}

impl std::error::Error for Error {}

#[derive(Debug, Clone, Deserialize)]
pub struct Config {
    pub d_model: usize,
    pub layers: usize,
    pub heads: usize,
    pub ff: usize,
    pub max_len: usize,
    pub local_heads: usize,
    pub overlap: bool,
}

/// The token ids the sentence mask and the overlap flag count on.
#[derive(Debug, Clone, Copy, Deserialize)]
pub struct Marks {
    pub pad: u32,
    pub src: u32,
    pub body: u32,
    pub stop: u32,
    pub words_from: u32,
}

impl Config {
    /// Refused unless the pass can run on it. The upper bounds are far above
    /// any core we train (128 wide, 576 tokens): they keep a file's header
    /// from asking for arithmetic that overflows or memory without end.
    fn check(&self) -> Result<(), Error> {
        let within = |name: &str, value: usize, most: usize| match value {
            v if (1..=most).contains(&v) => Ok(()),
            v => Err(Error::Format(format!("{name} is {v}, not 1 to {most}"))),
        };
        within("d_model", self.d_model, 4096)?;
        within("ff", self.ff, 65_536)?;
        within("layers", self.layers, 64)?;
        within("max_len", self.max_len, 65_536)?;
        if self.heads == 0
            || !self.d_model.is_multiple_of(self.heads)
            || self.local_heads >= self.heads
        {
            let (heads, local) = (self.heads, self.local_heads);
            return Err(Error::Format(format!(
                "{heads} heads ({local} local) do not fit the width"
            )));
        }
        Ok(())
    }
}

#[derive(Deserialize)]
struct Named {
    name: String,
    shape: Vec<usize>,
}

#[derive(Deserialize)]
struct Head {
    format: String,
    kind: String,
    config: Config,
    marks: Marks,
    tensors: Vec<Named>,
}

pub struct Tensor {
    pub shape: Vec<usize>,
    pub values: Vec<f32>,
}

pub struct Weights {
    pub config: Config,
    pub marks: Marks,
    tensors: BTreeMap<String, Tensor>,
}

impl Weights {
    pub fn read(bytes: &[u8]) -> Result<Self, Error> {
        let end = bytes.iter().position(|&b| b == b'\n');
        let end = end.ok_or_else(|| Error::Format("no header line".into()))?;
        let head: Head = serde_json::from_slice(&bytes[..end])
            .map_err(|e| Error::Format(format!("header: {e}")))?;
        if head.format != FORMAT || head.kind != "evaluate" {
            let found = format!("{} {}", head.format, head.kind);
            return Err(Error::Format(format!("{found}, not {FORMAT} evaluate")));
        }
        head.config.check()?;
        let tensors = split(&bytes[end + 1..], head.tensors)?;
        Ok(Self {
            config: head.config,
            marks: head.marks,
            tensors,
        })
    }

    /// A tensor by name, refused unless it has the shape the pass counts on.
    pub fn take(&mut self, name: &str, shape: &[usize]) -> Result<Vec<f32>, Error> {
        let tensor = self.tensors.remove(name);
        let tensor = tensor.ok_or_else(|| Error::Format(format!("{name} is missing")))?;
        if tensor.shape != shape {
            let found = &tensor.shape;
            return Err(Error::Format(format!("{name} is {found:?}, not {shape:?}")));
        }
        Ok(tensor.values)
    }

    /// Every tensor must have been taken: one the pass does not know would
    /// be weights silently left out.
    pub fn finish(self) -> Result<(), Error> {
        match self.tensors.keys().next() {
            Some(name) => Err(Error::Format(format!(
                "{name} is not a tensor of this core"
            ))),
            None => Ok(()),
        }
    }

    /// The first size of a tensor: the vocabulary is read off the weights.
    pub fn rows(&self, name: &str) -> Result<usize, Error> {
        let tensor = self.tensors.get(name);
        let first = tensor.and_then(|t| t.shape.first().copied());
        first.ok_or_else(|| Error::Format(format!("{name} is missing")))
    }
}

/// A tensor's values, refused if one is not a number: it would turn every
/// logit into NaN with no error anywhere.
fn numbers(name: &str, bytes: &[u8]) -> Result<Vec<f32>, Error> {
    let floats = bytes
        .chunks_exact(4)
        .map(|b| f32::from_le_bytes([b[0], b[1], b[2], b[3]]));
    let floats: Vec<f32> = floats.collect();
    match floats.iter().all(|v| v.is_finite()) {
        true => Ok(floats),
        false => Err(Error::Format(format!(
            "{name} holds a value that is not a number"
        ))),
    }
}

fn split(mut values: &[u8], named: Vec<Named>) -> Result<BTreeMap<String, Tensor>, Error> {
    let mut tensors = BTreeMap::new();
    for Named { name, shape } in named {
        let count = shape.iter().try_fold(1usize, |n, &d| n.checked_mul(d));
        let bytes = count
            .and_then(|n| n.checked_mul(4))
            .filter(|&n| n <= values.len());
        let bytes = bytes.ok_or_else(|| Error::Format(format!("{name} is cut short")))?;
        let (own, rest) = values.split_at(bytes);
        if tensors.contains_key(&name) {
            return Err(Error::Format(format!("{name} is named twice")));
        }
        let own = numbers(&name, own)?;
        tensors.insert(name, Tensor { shape, values: own });
        values = rest;
    }
    if !values.is_empty() {
        return Err(Error::Format(format!(
            "{} bytes after the last tensor",
            values.len()
        )));
    }
    Ok(tensors)
}
