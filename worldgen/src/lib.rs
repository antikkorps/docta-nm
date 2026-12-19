//! Procedural generator of fictional worlds, their sources and questions.
//! Deterministic by construction: no LLM, no OS randomness.

pub mod clauses;
pub mod common_forms;
pub mod corpus;
pub mod dataset;
pub mod date_parts;
pub mod date_read;
pub mod dates;
pub mod draws;
pub mod export;
pub mod frames;
pub mod grammar;
pub mod hedges;
pub mod joined;
pub mod jsonl;
pub mod liars;
pub mod mention_draws;
pub mod mentions;
pub mod model;
pub mod more_comparisons;
pub mod more_questions;
pub mod names;
pub mod openers;
pub mod phrasings;
pub mod pool;
pub mod pronouns;
pub mod questions;
pub mod seed;
pub mod shared_frames;
pub mod sources;
pub mod split;
pub mod templates;
pub mod traps;
pub mod verbal_forms;
pub mod what_names;
pub mod world;
