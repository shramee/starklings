// deep1: an opened value becomes a division
//
// Goal: check a claimed value "t(z) = v" for a point z outside the table.
// If v is right, (t(X) - v) / (X - z) is a polynomial. If v is a lie, it is not.
// Book: Chapter 6, One surprise question.

use stark_kit::field::{inv, mul, pow, sub};
use stark_kit::poly::{eval, interpolate};

/// values[i] is t at points[i]. Returns (t(x) - v) / (x - z) at every point x.
/// z is not one of the points.
fn quotient_table(points: &[u64], values: &[u64], z: u64, v: u64) -> Vec<u64> {
    points
        .iter()
        .zip(values)
        .map(|(&x, &t)| mul(sub(t, v), inv(sub(x, z))))
        .collect()
}

// Don't change the tests
fn degree_of_quotient(claimed: u64) -> usize {
    let t = [57, 14, 92, 34];
    let points: Vec<u64> = (0..16).map(|i| mul(5, pow(8, i))).collect();
    let values: Vec<u64> = points.iter().map(|&x| eval(&t, x)).collect();
    let q = quotient_table(&points, &values, 9, claimed);
    interpolate(&points, &q).len().saturating_sub(1)
}

#[test]
fn the_true_value_gives_a_low_degree_table() {
    // t(9) = 23, and dividing by (X - 9) lowers the degree from 3 to 2.
    assert_eq!(degree_of_quotient(23), 2);
}

#[test]
fn a_lie_does_not() {
    for lie in [0, 22, 24, 96] {
        assert!(degree_of_quotient(lie) > 3, "claim t(9) = {lie}");
    }
}
