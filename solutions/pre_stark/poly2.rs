// poly2: from a table to a polynomial
//
// Goal: find the one polynomial of degree at most n - 1 through n points.
// Book: Chapter 3, The table becomes a polynomial.
//
//
//     ys[i] * product over j != i of (X - xs[j]) / (xs[i] - xs[j])

use stark_kit::field::{inv, sub};
// `add`, `scale` and `mul` work on whole polynomials.
use stark_kit::poly::{add, eval, mul, scale, Poly};

fn interpolate(xs: &[u64], ys: &[u64]) -> Poly {
    // The factor (X - xj) is the list [sub(0, xj), 1].
    let mut out = Poly::new();
    for i in 0..xs.len() {
        let mut term = vec![ys[i]];
        for j in 0..xs.len() {
            if i != j {
                term = mul(&term, &[sub(0, xs[j]), 1]);
                term = scale(&term, inv(sub(xs[i], xs[j])));
            }
        }
        out = add(&out, &term);
    }
    out
}

// Don't change the tests
const H: [u64; 4] = [1, 22, 96, 75];

#[test]
fn the_trace_polynomial() {
    assert_eq!(interpolate(&H, &[3, 10, 4, 17]), vec![57, 14, 92, 34]);
}

#[test]
fn one_wrong_cell_shows_almost_everywhere() {
    let honest = interpolate(&H, &[3, 10, 4, 17]);
    let cheat = interpolate(&H, &[3, 10, 4, 18]);
    let differ = (0..97).filter(|&x| eval(&honest, x) != eval(&cheat, x));
    assert!(differ.count() >= 94);
}
