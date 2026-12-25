//! A core read from its file, and the Evaluate core's answer: token ids in,
//! the logit of "this is enough" out. The Read core's answer is in `read.rs`.

use crate::layer::{Layer, Norm};
use crate::math::{add, dot};
use crate::sentences::{overlap, sentence_ids};
use crate::vocab::{Excerpt, Vocab, readable};
use crate::weights::{Config, Error, Marks, Weights};

pub struct Core {
    pub config: Config,
    pub(crate) marks: Marks,
    pub(crate) vocab: Vocab,
    vocabulary: usize,
    tokens: Vec<f32>,
    positions: Vec<f32>,
    /// Two rows: a word the question does not hold, then one it does.
    shared: Option<Vec<f32>>,
    layers: Vec<Layer>,
    pub(crate) norm: Norm,
    pub(crate) head: (Vec<f32>, f32),
    /// A Read core's second pointer: the name to search next.
    pub(crate) bridge: Option<(Vec<f32>, f32)>,
}

/// The core's words, refused unless there is one per row of its tokens.
fn vocab_of(w: &mut Weights, rows: usize) -> Result<Vocab, Error> {
    let vocab = Vocab::new(std::mem::take(&mut w.vocab), w.config.name_runs)?;
    match vocab.len() {
        words if words == rows => Ok(vocab),
        words => Err(Error::Format(format!(
            "{words} words for {rows} token rows"
        ))),
    }
}

/// A Read core's second pointer, absent from an Evaluate core.
fn second_pointer(w: &mut Weights, d: usize) -> Result<Option<(Vec<f32>, f32)>, Error> {
    if !w.points {
        return Ok(None);
    }
    Ok(Some((
        w.take("bridge.weight", &[1, d])?,
        w.take("bridge.bias", &[1])?[0],
    )))
}

impl Core {
    /// A core from the bytes `docta_train.export_core` wrote.
    pub fn read(bytes: &[u8]) -> Result<Self, Error> {
        let mut w = Weights::read(bytes)?;
        let config = w.config.clone();
        let (d, vocabulary) = (config.d_model, w.rows("tokens.weight")?);
        let shared = config
            .overlap
            .then(|| w.take("shared.weight", &[2, d]))
            .transpose()?;
        let layers = (0..config.layers).map(|k| Layer::read(&mut w, k));
        let layers = layers.collect::<Result<_, _>>()?;
        let vocab = vocab_of(&mut w, vocabulary)?;
        let bridge = second_pointer(&mut w, d)?;
        let core = Self {
            marks: w.marks,
            vocab,
            vocabulary,
            tokens: w.take("tokens.weight", &[vocabulary, d])?,
            positions: w.take("positions.weight", &[config.max_len, d])?,
            shared,
            layers,
            norm: Norm::read(&mut w, "norm", d)?,
            head: (
                w.take("head.weight", &[1, d])?,
                w.take("head.bias", &[1])?[0],
            ),
            bridge,
            config,
        };
        w.finish().map(|()| core)
    }

    /// A Read core, which points at a word; otherwise an Evaluate core,
    /// which judges whether what was read is enough.
    pub fn points(&self) -> bool {
        self.bridge.is_some()
    }

    /// The ids the core reads for a question and its excerpts, those that
    /// fit whole.
    pub fn tokens(&self, question: &str, excerpts: &[Excerpt]) -> Vec<u32> {
        let read = readable(question, excerpts, self.config.max_len);
        self.vocab.encode(question, read)
    }

    /// The logit of "what was read is enough" for a question and its excerpts.
    pub fn enough(&self, question: &str, excerpts: &[Excerpt]) -> Result<f32, Error> {
        self.logit(&self.tokens(question, excerpts))
    }

    /// The logit of "what was read is enough" for one question and its
    /// excerpts, as token ids (`words.py`): the sign is the decision at a
    /// threshold of one half.
    pub fn logit(&self, ids: &[u32]) -> Result<f32, Error> {
        if self.bridge.is_some() {
            return Err(Error::Input(
                "a Read core points at a word, it does not judge".into(),
            ));
        }
        let x = self.encoded(ids)?;
        // Only the first token (<cls>) is read by the head.
        let first = self.norm.apply(&x[..self.config.d_model]);
        Ok(dot(&first, &self.head.0) + self.head.1)
    }

    /// Each token read in context, one row of `d_model` values per token,
    /// before the last norm.
    pub(crate) fn encoded(&self, ids: &[u32]) -> Result<Vec<f32>, Error> {
        let mut x = self.embed(ids)?;
        let sentence = sentence_ids(ids, self.marks);
        let local = self.config.local_heads;
        // The first heads read within their sentence only; the others read all.
        let sees =
            |head: usize, from: usize, to: usize| head >= local || sentence[from] == sentence[to];
        for layer in &self.layers {
            layer.apply(&mut x, self.config.heads, &sees);
        }
        Ok(x)
    }

    /// Refused unless the core can read these ids as one whole sequence.
    pub(crate) fn whole(&self, ids: &[u32]) -> Result<(), Error> {
        if ids.is_empty() || ids.len() > self.config.max_len {
            let (n, most) = (ids.len(), self.config.max_len);
            return Err(Error::Input(format!(
                "{n} tokens, the core reads 1 to {most}"
            )));
        }
        if let Some(id) = ids.iter().find(|&&id| id as usize >= self.vocabulary) {
            return Err(Error::Input(format!("token {id} is not in its vocabulary")));
        }
        if ids.contains(&self.marks.pad) {
            // PyTorch hides padding from every head; this pass reads one
            // sequence whole and has no such mask.
            let pad = self.marks.pad;
            return Err(Error::Input(format!(
                "token {pad} is padding, which one sequence never holds"
            )));
        }
        Ok(())
    }

    fn embed(&self, ids: &[u32]) -> Result<Vec<f32>, Error> {
        let d = self.config.d_model;
        self.whole(ids)?;
        let mut x = Vec::with_capacity(ids.len() * d);
        ids.iter()
            .for_each(|&id| x.extend_from_slice(&self.tokens[id as usize * d..][..d]));
        add(&mut x, &self.positions);
        if let Some(shared) = &self.shared {
            let flags = overlap(ids, self.marks);
            let rows = flags.iter().map(|&f| &shared[usize::from(f) * d..][..d]);
            x.chunks_exact_mut(d)
                .zip(rows)
                .for_each(|(row, flag)| add(row, flag));
        }
        Ok(x)
    }
}
