// constraint1: rules as divisions
//
// Goal: turn the step rule and the boundary rule into two divisions.
// An honest trace leaves no remainder.
// Book: Chapter 4, and "The two rules" in Chapter 9.
//
//     q_step = (t(22X) - t(X)^2 - 1) / ((X - 1)(X - 22)(X - 96))
//     q_last = (t(X) - output) / (X - 75)

use stark_kit::field::sub;
use stark_kit::poly::{add, divide, interpolate, mul, scale, shift, Poly};

/// The step rule holds on rows 0, 1 and 2.
fn step_quotient(t: &[u64]) -> (Poly, Poly) {
    // `shift(t, 22)` is t(22X), the next row. -1 is 96 in this field.
    let step = add(&shift(t, 22), &scale(&add(&mul(t, t), &[1]), 96));
    let rows = mul(&mul(&[96, 1], &[sub(0, 22), 1]), &[sub(0, 96), 1]);
    divide(&step, &rows)
}

/// The last row, at X = 75, holds `output`.
fn last_quotient(t: &[u64], output: u64) -> (Poly, Poly) {
    divide(&add(t, &[sub(0, output)]), &[sub(0, 75), 1])
}

// Don't change the tests
fn trace_polynomial(rows: [u64; 4]) -> Poly {
    interpolate(&[1, 22, 96, 75], &rows)
}

#[test]
fn an_honest_trace_leaves_no_remainder() {
    let t = trace_polynomial([3, 10, 4, 17]);
    assert_eq!(step_quotient(&t), (vec![18, 4, 31, 8], vec![]));
    assert_eq!(last_quotient(&t, 17), (vec![90, 23, 34], vec![]));
}

#[test]
fn a_false_trace_leaves_a_remainder() {
    let t = trace_polynomial([3, 10, 4, 18]);
    assert_eq!(step_quotient(&t).1, vec![30, 48, 19]);
    assert!(!last_quotient(&t, 17).1.is_empty());
}
