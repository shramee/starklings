// toy2: the composition polynomial
//
// Goal: all the rules in one polynomial C = q_step + alpha * q_last.
// Book: "The two rules" in Chapter 9 and "Commit to the composition" in Chapter 10.
//
//     q_step = (t(22X) - t(X)^2 - 1) / Z_step
//     q_last = (t(X) - output) / (X - 75)

use stark_kit::field::sub;
use stark_kit::merkle::{merkle_tree, pairs, root};
// Polynomial helpers: add, scale, mul, divide (quotient, remainder), shift.
use stark_kit::poly::{add, divide, interpolate, mul, scale, shift, Poly};
use stark_kit::toy::{eval_domain, evaluate_on, trace_domain, z_step};

/// Returns (C, remainder of the step division, remainder of the last-row division).
fn composition(t: &[u64], output: u64, alpha: u64) -> (Poly, Poly, Poly) {
    // t(22X) is shift(t, 22). Minus one is 96 in this field.
    // z_step() is the denominator of the step rule.
    let step = add(&shift(t, 22), &scale(&add(&mul(t, t), &[1]), 96));
    let last = add(t, &[sub(0, output)]);
    let (q_step, r_step) = divide(&step, &z_step());
    let (q_last, r_last) = divide(&last, &[sub(0, 75), 1]);
    (add(&q_step, &scale(&q_last, alpha)), r_step, r_last)
}

// Don't change the tests
#[test]
fn an_honest_trace_divides_evenly() {
    let t = interpolate(&trace_domain(), &[3, 10, 4, 17]);
    let (c, r_step, r_last) = composition(&t, 17, 12);
    assert_eq!((r_step, r_last), (vec![], vec![]));
    assert_eq!(c, vec![31, 86, 51, 8]);
    let tree = merkle_tree(&pairs(&evaluate_on(&c, &eval_domain())));
    assert_eq!(
        root(&tree),
        "36bb71abf0e0a0777675ac6f53b85360ad11d3fcac39f31f829bf01fa3b7475a"
    );
}

#[test]
fn a_false_trace_does_not() {
    let t = interpolate(&trace_domain(), &[3, 10, 4, 18]);
    assert_eq!(composition(&t, 18, 12).1, vec![30, 48, 19]);
}
