// domain1: roots of unity and domains
//
// Goal: build the two sets of points the STARK uses.
// Book: Chapter 7 (why pairs x, -x matter) and Chapter 9, A field and two domains.

use stark_kit::field::{mul, pow, P};

/// The smallest n >= 1 with a^n = 1.
fn order(a: u64) -> u64 {
    (1..P).find(|&n| pow(a, n) == 1).unwrap()
}

/// One point per row: the powers 22^0, 22^1, 22^2, 22^3.
fn trace_domain() -> Vec<u64> {
    (0..4).map(|i| pow(22, i)).collect()
}

/// The committed spots: 5 times each of 8^0, 8^1, ..., 8^15.
fn eval_domain() -> Vec<u64> {
    (0..16).map(|i| mul(5, pow(8, i))).collect()
}

// Don't change the tests
#[test]
fn orders() {
    assert_eq!(order(5), 96, "powers of 5 reach every non-zero number");
    assert_eq!(order(22), 4);
    assert_eq!(order(8), 16);
}

#[test]
fn the_trace_domain() {
    assert_eq!(trace_domain(), vec![1, 22, 96, 75]);
}

#[test]
fn the_evaluation_domain() {
    let d = eval_domain();
    assert_eq!(d[..4], [5, 40, 29, 38]);
    assert!(
        d.iter().all(|x| !trace_domain().contains(x)),
        "no row in it"
    );
    // The second half holds the negatives of the first half.
    for i in 0..8 {
        assert_eq!(d[i + 8], P - d[i]);
    }
}
