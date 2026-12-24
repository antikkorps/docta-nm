//! A core file is read from disk and may be anything: every file the pass
//! cannot run on is refused with an error, never a panic.

use docta_engine::Core;

#[derive(Clone, Copy)]
struct Shape {
    d: usize,
    ff: usize,
    layers: usize,
    heads: usize,
    max_len: usize,
}

const SANE: Shape = Shape {
    d: 8,
    ff: 4,
    layers: 1,
    heads: 2,
    max_len: 6,
};

fn tensors(s: Shape) -> Vec<(String, Vec<usize>)> {
    let mut all = vec![
        ("tokens.weight".to_string(), vec![12, s.d]),
        ("positions.weight".into(), vec![s.max_len, s.d]),
    ];
    for k in 0..s.layers.min(2) {
        let at = format!("encoder.layers.{k}");
        all.extend([
            (
                format!("{at}.self_attn.in_proj_weight"),
                vec![s.d.wrapping_mul(3), s.d],
            ),
            (
                format!("{at}.self_attn.in_proj_bias"),
                vec![s.d.wrapping_mul(3)],
            ),
            (format!("{at}.self_attn.out_proj.weight"), vec![s.d, s.d]),
            (format!("{at}.self_attn.out_proj.bias"), vec![s.d]),
            (format!("{at}.linear1.weight"), vec![s.ff, s.d]),
            (format!("{at}.linear1.bias"), vec![s.ff]),
            (format!("{at}.linear2.weight"), vec![s.d, s.ff]),
            (format!("{at}.linear2.bias"), vec![s.d]),
            (format!("{at}.norm1.weight"), vec![s.d]),
            (format!("{at}.norm1.bias"), vec![s.d]),
            (format!("{at}.norm2.weight"), vec![s.d]),
            (format!("{at}.norm2.bias"), vec![s.d]),
        ]);
    }
    all.extend([
        ("norm.weight".to_string(), vec![s.d]),
        ("norm.bias".into(), vec![s.d]),
        ("head.weight".into(), vec![1, s.d]),
        ("head.bias".into(), vec![1]),
    ]);
    all
}

/// A core file of zeros with this header; values are cut at 1 MB so a
/// huge announced shape costs the test nothing.
fn file(s: Shape, tensors: &[(String, Vec<usize>)]) -> Vec<u8> {
    let named: Vec<_> = tensors
        .iter()
        .map(|(name, shape)| serde_json::json!({"name": name, "shape": shape}))
        .collect();
    let head = serde_json::json!({
        "format": "docta-core-v2", "kind": "evaluate",
        "config": {"d_model": s.d, "layers": s.layers, "heads": s.heads, "ff": s.ff,
                   "max_len": s.max_len, "local_heads": 0, "overlap": false, "name_runs": false},
        "marks": {"pad": 0, "src": 5, "body": 6, "stop": 7, "words_from": 8},
        "vocab": ["<pad>", "<cls>", "<unk>", "<num>", "<name>", "<src>", "<body>", "<stop>",
                  "<name_1>", "<name_2>", "<name_3>", "<name_4>"],
        "tensors": named,
    });
    let count = tensors
        .iter()
        .map(|(_, shape)| shape.iter().fold(1usize, |n, &d| n.saturating_mul(d)));
    let bytes = count.fold(0usize, |n, c| n.saturating_add(c.saturating_mul(4)));
    [
        head.to_string().as_bytes(),
        b"\n",
        &vec![0u8; bytes.min(1 << 20)],
    ]
    .concat()
}

fn refused(s: Shape) -> String {
    Core::read(&file(s, &tensors(s)))
        .err()
        .expect("refused")
        .to_string()
}

#[test]
fn a_sane_file_of_zeros_is_read_and_answers() {
    let core = Core::read(&file(SANE, &tensors(SANE))).unwrap();
    assert_eq!(core.logit(&[1, 2]).unwrap(), 0.0);
}

#[test]
fn a_shape_the_pass_cannot_run_on_is_refused() {
    assert!(refused(Shape { d: 0, ..SANE }).contains("d_model"));
    assert!(refused(Shape { ff: 0, ..SANE }).contains("ff"));
    assert!(refused(Shape { layers: 0, ..SANE }).contains("layers"));
    assert!(refused(Shape { max_len: 0, ..SANE }).contains("max_len"));
    assert!(refused(Shape { heads: 3, ..SANE }).contains("heads"));
    assert!(refused(Shape { heads: 0, ..SANE }).contains("heads"));
}

#[test]
fn a_shape_too_large_to_be_a_small_core_is_refused_before_any_arithmetic() {
    let (huge, third) = (usize::MAX, 6_148_914_691_236_517_206);
    assert!(
        refused(Shape {
            d: third,
            heads: 1,
            ..SANE
        })
        .contains("d_model")
    );
    assert!(
        refused(Shape {
            max_len: huge,
            ..SANE
        })
        .contains("max_len")
    );
    assert!(
        refused(Shape {
            layers: huge,
            ..SANE
        })
        .contains("layers")
    );
    assert!(refused(Shape { ff: huge, ..SANE }).contains("ff"));
}

#[test]
fn a_tensor_missing_misshapen_unknown_or_named_twice_is_refused() {
    let read = |tensors: &[(String, Vec<usize>)]| {
        Core::read(&file(SANE, tensors)).err().unwrap().to_string()
    };
    let all = tensors(SANE);
    assert!(read(&all[..all.len() - 1]).contains("head.bias is missing"));
    let mut flat = all.clone();
    flat[0].1 = vec![12, 4];
    assert!(read(&flat).contains("tokens.weight is [12, 4], not [12, 8]"));
    let extra = [all.clone(), vec![("junk".to_string(), vec![3])]].concat();
    assert!(read(&extra).contains("junk is not a tensor of this core"));
    let twice = [all.clone(), vec![all[0].clone()]].concat();
    assert!(read(&twice).contains("tokens.weight is named twice"));
}

#[test]
fn a_value_that_is_not_a_number_is_refused() {
    let mut bytes = file(SANE, &tensors(SANE));
    let last = bytes.len() - 4;
    bytes[last..].copy_from_slice(&f32::NAN.to_le_bytes());
    assert!(
        Core::read(&bytes)
            .err()
            .unwrap()
            .to_string()
            .contains("head.bias holds a value that is not a number")
    );
}

#[test]
fn padding_is_refused_since_the_pass_reads_one_whole_sequence() {
    let core = Core::read(&file(SANE, &tensors(SANE))).unwrap();
    let why = core.logit(&[1, 0, 2]).unwrap_err().to_string();
    assert!(why.contains("token 0 is padding"), "{why}");
}

/// The header's kind rewritten, tensors as they were.
fn of_kind(kind: &str, tensors: &[(String, Vec<usize>)]) -> String {
    let bytes = file(SANE, tensors);
    let text = String::from_utf8_lossy(&bytes).replacen("\"evaluate\"", &format!("\"{kind}\""), 1);
    Core::read(text.as_bytes())
        .err()
        .expect("refused")
        .to_string()
}

#[test]
fn a_kind_and_its_pointers_must_agree() {
    let bridge = [
        ("bridge.weight".to_string(), vec![1, SANE.d]),
        ("bridge.bias".to_string(), vec![1]),
    ];
    assert!(of_kind("read", &tensors(SANE)).contains("bridge.weight is missing"));
    let both = [tensors(SANE), bridge.to_vec()].concat();
    assert!(of_kind("evaluate", &both).contains("is not a tensor of this core"));
    assert!(
        of_kind("confront", &tensors(SANE))
            .contains("confront, not docta-core-v2 evaluate or read")
    );
}

#[test]
fn marks_that_are_not_the_vocabulary_s_own_are_refused() {
    let bytes = file(SANE, &tensors(SANE));
    let moved = String::from_utf8_lossy(&bytes).replacen("\"body\":6", "\"body\":9", 1);
    let why = Core::read(moved.as_bytes())
        .err()
        .expect("refused")
        .to_string();
    assert!(why.contains("marks"), "{why}");
}
