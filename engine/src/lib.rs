//! Serves a trained core without Python: reads its weights in the format
//! `docta_train.export_core` writes and runs the same forward pass as
//! `model.py`, in code we own. A test compares the two number by number.

mod evaluate;
mod layer;
mod math;
mod sentences;
mod weights;

pub use evaluate::Core;
pub use weights::{Config, Error, Marks};
