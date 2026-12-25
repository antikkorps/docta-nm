//! Serves a trained core without Python: reads its weights in the format
//! `docta_train.export_core` writes and runs the same forward pass as
//! `model.py`, in code we own. A test compares the two number by number.

mod config;
mod dates;
mod evaluate;
mod layer;
mod math;
mod ranks;
mod read;
mod sentences;
mod unicode;
#[rustfmt::skip]
mod unicode_tables;
mod vocab;
mod weights;
mod words;

pub use evaluate::Core;
pub use read::{JUDGES, POINTS, Pointed};
pub use vocab::{Excerpt, Vocab};
pub use weights::{Config, Error, Marks};
