// poly1: a polynomial is a list
//
// Goal: evaluate a polynomial. The list [7, 0, 2] means 7 + 2X^2.
// Book: Chapter 3, The table becomes a polynomial.

use stark_kit::field::{add, mul};

/// f(x), where f[i] is the coefficient of X^i.
fn eval(f: &[u64], x: u64) -> u64 {
    // Horner's rule: start from the highest coefficient and repeat
    // total = total * x + coefficient.
    f.iter().rev().fold(0, |total, &c| add(mul(total, x), c))
}

// Don't change the tests
#[test]
fn small_cases() {
    assert_eq!(eval(&[7, 0, 2], 3), 25);
    assert_eq!(eval(&[], 5), 0);
}

#[test]
fn the_trace_as_a_polynomial() {
    // t(X) = 57 + 14X + 92X^2 + 34X^3 holds the trace at 1, 22, 96 and 75.
    let t = [57, 14, 92, 34];
    let rows: Vec<u64> = [1, 22, 96, 75].iter().map(|&x| eval(&t, x)).collect();
    assert_eq!(rows, vec![3, 10, 4, 17]);
}
