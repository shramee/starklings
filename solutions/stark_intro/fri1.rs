// fri1: fold a polynomial in half
//
// Goal: split f into even and odd powers, and mix the two halves with beta.
// The same result can be read off the values f(x) and f(-x).
// Book: Chapter 7, Folding: the low-degree test.
//
//     f(X) = even(X^2) + X * odd(X^2)
//     folded(Y) = even(Y) + beta * odd(Y)

use stark_kit::field::{add, inv, mul, sub, P};
use stark_kit::poly::{eval, Poly};

/// The coefficients of even(Y) + beta * odd(Y).
fn fold_poly(f: &[u64], beta: u64) -> Poly {
    // Coefficients 0 and 1 make the first new one, 2 and 3 the second.
    f.chunks(2)
        .map(|c| add(c[0], mul(beta, c.get(1).copied().unwrap_or(0))))
        .collect()
}

/// The folded polynomial at x^2, from fx = f(x) and fnx = f(-x) alone.
fn fold_pair(x: u64, fx: u64, fnx: u64, beta: u64) -> u64 {
    // even = (fx + fnx) / 2,   odd = (fx - fnx) / (2x)
    let even = mul(add(fx, fnx), inv(2));
    let odd = mul(sub(fx, fnx), inv(mul(2, x)));
    add(even, mul(beta, odd))
}

// Don't change the tests
#[test]
fn the_fold_from_the_book() {
    assert_eq!(fold_poly(&[35, 85, 37], 14), vec![61, 37]);
    // F(5) = 27 and F(92) = 50 fold to 16, the value at 25.
    assert_eq!(fold_pair(5, 27, 50, 14), 16);
}

#[test]
fn both_ways_agree() {
    let f = [3, 1, 4, 1, 5, 9, 2, 6];
    let folded = fold_poly(&f, 58);
    assert_eq!(folded.len(), 4, "half as many coefficients");
    for x in 1..P {
        let (fx, fnx) = (eval(&f, x), eval(&f, P - x));
        assert_eq!(
            fold_pair(x, fx, fnx, 58),
            eval(&folded, mul(x, x)),
            "x = {x}"
        );
    }
}
