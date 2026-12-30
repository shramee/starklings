// toy5: the two folds
//
// Goal: fold F from 16 values to 8, then from 8 to 4.
// Book: Chapter 7, and "First fold" and "Second fold" in Chapter 10.

use stark_kit::field::mul;
// `fold_pair(x, f(x), f(-x), beta)` is the folded value at x^2.
use stark_kit::fri::fold_pair;
use stark_kit::merkle::{merkle_tree, pairs, root};
use stark_kit::toy::eval_domain;

/// Returns the 8 values after folding with beta0 and the 4 after beta1.
fn fri_layers(f0: &[u64], beta0: u64, beta1: u64) -> (Vec<u64>, Vec<u64>) {
    // In the 16 spots d, the pair of i is i + 8. After one fold the points are
    // d[i]^2 for i in 0..8, and the pair of i is i + 4.
    let d = eval_domain();
    let f1: Vec<u64> = (0..8)
        .map(|i| fold_pair(d[i], f0[i], f0[i + 8], beta0))
        .collect();
    let f2 = (0..4)
        .map(|i| fold_pair(mul(d[i], d[i]), f1[i], f1[i + 4], beta1))
        .collect();
    (f1, f2)
}

// Don't change the tests
const F: [u64; 16] = [
    27, 70, 55, 45, 21, 18, 62, 13, 50, 60, 72, 84, 42, 89, 48, 95,
];

#[test]
fn the_layers_from_the_book() {
    let (f1, f2) = fri_layers(&F, 14, 8);
    assert_eq!(f1, vec![16, 91, 41, 42, 9, 31, 81, 80]);
    assert_eq!(f2, vec![66; 4]);
    assert_eq!(
        root(&merkle_tree(&pairs(&f1))),
        "208cf19e2efc3c5326a495df436cde9b975423382d90d1a45115bcf8c9c8b3aa"
    );
}
