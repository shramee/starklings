// fri2: fold a whole table
//
// Goal: halve a table of values. A table from a low-degree polynomial ends in
// one repeated value, and a bad table does not.
// Book: Chapter 7, and "First fold" and "Second fold" in Chapter 10.

use stark_kit::field::{mul, pow};
// `fold_pair(x, f(x), f(-x), beta)` is the folded value at x^2.
use stark_kit::fri::fold_pair;

/// The second half of `points` holds the negatives of the first half, so
/// values[i] and values[i + half] are f(x) and f(-x).
/// Returns the points x^2 and the folded values: half as many of each.
fn fold_layer(points: &[u64], values: &[u64], beta: u64) -> (Vec<u64>, Vec<u64>) {
    let half = points.len() / 2;
    let squares = (0..half).map(|i| mul(points[i], points[i])).collect();
    let folded = (0..half)
        .map(|i| fold_pair(points[i], values[i], values[i + half], beta))
        .collect();
    (squares, folded)
}

// Don't change the tests
// F at the 16 spots, from the table in Chapter 10.
const F: [u64; 16] = [
    27, 70, 55, 45, 21, 18, 62, 13, 50, 60, 72, 84, 42, 89, 48, 95,
];

fn fold_twice(f: &[u64]) -> Vec<u64> {
    let d: Vec<u64> = (0..16).map(|i| mul(5, pow(8, i))).collect();
    let (points, layer1) = fold_layer(&d, f, 14);
    fold_layer(&points, &layer1, 8).1
}

#[test]
fn sixteen_to_eight() {
    let d: Vec<u64> = (0..16).map(|i| mul(5, pow(8, i))).collect();
    assert_eq!(
        fold_layer(&d, &F, 14).1,
        vec![16, 91, 41, 42, 9, 31, 81, 80]
    );
}

#[test]
fn a_low_degree_table_ends_in_one_value() {
    assert_eq!(fold_twice(&F), vec![66; 4]);
}

#[test]
fn a_bad_table_does_not() {
    let mut bad = F;
    bad[3] += 1;
    assert_ne!(fold_twice(&bad), vec![66; 4]);
}
