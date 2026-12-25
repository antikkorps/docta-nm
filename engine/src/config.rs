//! What a core's file says of its shape, checked before anything is computed.

use serde::Deserialize;

use crate::weights::Error;

#[derive(Debug, Clone, Deserialize)]
pub struct Config {
    pub d_model: usize,
    pub layers: usize,
    pub heads: usize,
    pub ff: usize,
    pub max_len: usize,
    pub local_heads: usize,
    pub overlap: bool,
    /// Whether a whole name is read as one rank: tokens only, no weight.
    pub name_runs: bool,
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
    pub fn check(&self) -> Result<(), Error> {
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

impl Marks {
    /// Refused unless they are the ids every vocabulary gives its special
    /// tokens (`words.py`, `SPECIAL`): the tokens are made with those, so a
    /// file saying otherwise would mask and point by other ids than it reads.
    pub fn check(&self) -> Result<(), Error> {
        let own = (self.pad, self.src, self.body, self.stop, self.words_from) == (0, 5, 6, 7, 8);
        match own {
            true => Ok(()),
            false => Err(Error::Format(
                "its marks are not the vocabulary's own".into(),
            )),
        }
    }
}
