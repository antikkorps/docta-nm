//! One pre-norm transformer layer, as `nn.TransformerEncoderLayer` computes
//! it with `norm_first`: attention then feed-forward, each added to its input.

use crate::math::{add, dot, layer_norm, linear, softmax};
use crate::weights::{Config, Error, Weights};

struct Linear {
    weight: Vec<f32>,
    bias: Vec<f32>,
}

pub struct Norm {
    gain: Vec<f32>,
    shift: Vec<f32>,
}

pub struct Layer {
    /// Query, key and value projections stacked, as PyTorch keeps them.
    project: Linear,
    out: Linear,
    up: Linear,
    down: Linear,
    before_attention: Norm,
    before_forward: Norm,
}

fn linear_of(w: &mut Weights, name: &str, outputs: usize, inputs: usize) -> Result<Linear, Error> {
    let (weight, bias) = match name.strip_suffix("in_proj") {
        Some(_) => (format!("{name}_weight"), format!("{name}_bias")),
        None => (format!("{name}.weight"), format!("{name}.bias")),
    };
    Ok(Linear {
        weight: w.take(&weight, &[outputs, inputs])?,
        bias: w.take(&bias, &[outputs])?,
    })
}

impl Norm {
    pub fn read(w: &mut Weights, name: &str, width: usize) -> Result<Self, Error> {
        let gain = w.take(&format!("{name}.weight"), &[width])?;
        Ok(Self {
            gain,
            shift: w.take(&format!("{name}.bias"), &[width])?,
        })
    }

    pub fn apply(&self, x: &[f32]) -> Vec<f32> {
        layer_norm(x, &self.gain, &self.shift)
    }
}

impl Layer {
    pub fn read(w: &mut Weights, index: usize) -> Result<Self, Error> {
        let Config { d_model: d, ff, .. } = w.config;
        let at = format!("encoder.layers.{index}");
        Ok(Self {
            project: linear_of(w, &format!("{at}.self_attn.in_proj"), 3 * d, d)?,
            out: linear_of(w, &format!("{at}.self_attn.out_proj"), d, d)?,
            up: linear_of(w, &format!("{at}.linear1"), ff, d)?,
            down: linear_of(w, &format!("{at}.linear2"), d, ff)?,
            before_attention: Norm::read(w, &format!("{at}.norm1"), d)?,
            before_forward: Norm::read(w, &format!("{at}.norm2"), d)?,
        })
    }

    /// `x` (one row of `d` values per token) after this layer. `sees(head,
    /// from, to)` says whether a head may attend from one token to another.
    pub fn apply(&self, x: &mut [f32], heads: usize, sees: &dyn Fn(usize, usize, usize) -> bool) {
        let d = self.out.bias.len();
        let read = self.attend(&self.before_attention.apply(x), heads, sees);
        add(x, &linear(&read, &self.out.weight, &self.out.bias, d));
        let mut wide = linear(
            &self.before_forward.apply(x),
            &self.up.weight,
            &self.up.bias,
            d,
        );
        wide.iter_mut().for_each(|v| *v = v.max(0.0));
        add(
            x,
            &linear(
                &wide,
                &self.down.weight,
                &self.down.bias,
                wide.len() / (x.len() / d),
            ),
        );
    }

    /// Each token's read of the others, heads side by side, before the
    /// output projection.
    fn attend(
        &self,
        x: &[f32],
        heads: usize,
        sees: &dyn Fn(usize, usize, usize) -> bool,
    ) -> Vec<f32> {
        let d = self.out.bias.len();
        let (width, length) = (d / heads, x.len() / d);
        // One row per token: its query, key and value, each `d` wide.
        let qkv = linear(x, &self.project.weight, &self.project.bias, d);
        let part = |token: usize, which: usize, head: usize| {
            let from = token * 3 * d + which * d + head * width;
            &qkv[from..from + width]
        };
        let mut out = vec![0.0; x.len()];
        let mut shares = vec![0.0; length];
        for head in 0..heads {
            for from in 0..length {
                for (to, share) in shares.iter_mut().enumerate() {
                    let score = dot(part(from, 0, head), part(to, 1, head)) / (width as f32).sqrt();
                    *share = if sees(head, from, to) {
                        score
                    } else {
                        f32::NEG_INFINITY
                    };
                }
                softmax(&mut shares);
                let read = &mut out[from * d + head * width..][..width];
                for (to, &share) in shares.iter().enumerate() {
                    read.iter_mut()
                        .zip(part(to, 2, head))
                        .for_each(|(r, v)| *r += share * v);
                }
            }
        }
        out
    }
}
