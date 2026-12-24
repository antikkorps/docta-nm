//! What code counts for the core instead of leaving it to attention
//! (`model.py`, `sentence_ids` and `overlap`): which sentence a token is
//! in, and which excerpt words the question also holds.

use crate::weights::Marks;

/// Which sentence each token is in: 0 for the question, then one number
/// per title and per body sentence.
pub fn sentence_ids(ids: &[u32], marks: Marks) -> Vec<u32> {
    let mut sentence = 0;
    let mut out = Vec::with_capacity(ids.len());
    for (at, &id) in ids.iter().enumerate() {
        let after_stop = at > 0 && ids[at - 1] == marks.stop;
        if id == marks.src || id == marks.body || after_stop {
            sentence += 1;
        }
        out.push(sentence);
    }
    out
}

/// True on each excerpt word the question also holds. Special tokens never
/// count; the question ends at the first source.
pub fn overlap(ids: &[u32], marks: Marks) -> Vec<bool> {
    let question = ids
        .iter()
        .position(|&id| id == marks.src)
        .unwrap_or(ids.len());
    let word = |id: u32| id >= marks.words_from;
    let asked: Vec<u32> = ids[..question]
        .iter()
        .copied()
        .filter(|&id| word(id))
        .collect();
    let shared = |(at, &id): (usize, &u32)| at >= question && word(id) && asked.contains(&id);
    ids.iter().enumerate().map(shared).collect()
}
