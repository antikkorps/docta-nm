//! The few operations a core's pass is made of, on rows of f32.

/// `x` (rows of `inputs` values) through a linear layer: one row of
/// `weight` (outputs x inputs) per output, as PyTorch stores it.
pub fn linear(x: &[f32], weight: &[f32], bias: &[f32], inputs: usize) -> Vec<f32> {
    let mut out = Vec::with_capacity(x.len() / inputs * bias.len());
    for row in x.chunks_exact(inputs) {
        for (w, b) in weight.chunks_exact(inputs).zip(bias) {
            out.push(dot(row, w) + b);
        }
    }
    out
}

/// Summed in eight running sums: a single one must add in order, which
/// keeps the compiler from using the processor's wide registers (measured
/// on a trained core: 51 ms an example before, see the experiment).
pub fn dot(a: &[f32], b: &[f32]) -> f32 {
    const LANES: usize = 8;
    let mut sums = [0.0f32; LANES];
    let (wide_a, wide_b) = (a.chunks_exact(LANES), b.chunks_exact(LANES));
    let rest = wide_a.remainder().iter().zip(wide_b.remainder());
    let rest: f32 = rest.map(|(x, y)| x * y).sum();
    for (x, y) in wide_a.zip(wide_b) {
        for lane in 0..LANES {
            sums[lane] += x[lane] * y[lane];
        }
    }
    sums.iter().sum::<f32>() + rest
}

/// Each row brought to mean 0 and variance 1, then scaled and shifted
/// (PyTorch's LayerNorm: the variance over the row, eps 1e-5).
pub fn layer_norm(x: &[f32], gain: &[f32], shift: &[f32]) -> Vec<f32> {
    let width = gain.len();
    let mut out = Vec::with_capacity(x.len());
    for row in x.chunks_exact(width) {
        let mean = row.iter().sum::<f32>() / width as f32;
        let var = row.iter().map(|v| (v - mean) * (v - mean)).sum::<f32>() / width as f32;
        let scale = 1.0 / (var + 1e-5).sqrt();
        let normed = row.iter().zip(gain.iter().zip(shift));
        out.extend(normed.map(|(v, (g, s))| (v - mean) * scale * g + s));
    }
    out
}

/// Scores turned into shares that sum to 1; a score of -inf gets none.
pub fn softmax(scores: &mut [f32]) {
    let top = scores.iter().copied().fold(f32::NEG_INFINITY, f32::max);
    let mut sum = 0.0;
    for s in scores.iter_mut() {
        *s = (*s - top).exp();
        sum += *s;
    }
    scores.iter_mut().for_each(|s| *s /= sum);
}

pub fn add(into: &mut [f32], other: &[f32]) {
    into.iter_mut().zip(other).for_each(|(a, b)| *a += b);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_nearly_flat_row_is_held_back_by_eps() {
        // Variance 1e-6, under eps: without eps the row would come out as -1, 1.
        let out = layer_norm(&[1.0, 1.002], &[1.0, 1.0], &[0.0, 0.0]);
        let expected = 1e-3 / (1e-6f32 + 1e-5).sqrt();
        assert!(
            (out[1] - expected).abs() < 1e-3 && (out[0] + expected).abs() < 1e-3,
            "{out:?}"
        );
    }

    #[test]
    fn a_token_no_head_may_see_gets_no_share() {
        let mut scores = [0.0, f32::NEG_INFINITY, 0.0];
        softmax(&mut scores);
        assert_eq!(scores, [0.5, 0.0, 0.5]);
    }
}
