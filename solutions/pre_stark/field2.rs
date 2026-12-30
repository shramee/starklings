// field2: division
//
// Goal: raise to a power, then use it to find inverses.
// Book: "Before you start" and Chapter 9, A field and two domains.

use stark_kit::field::{mul, P};

/// base multiplied by itself `exp` times.
fn pow(base: u64, exp: u64) -> u64 {
    // A plain loop is fine: the numbers here are tiny.
    (0..exp).fold(1, |result, _| mul(result, base))
}

/// The number that gives 1 when multiplied by `a`.
fn inv(a: u64) -> u64 {
    // Fermat: a^(P-1) = 1 for every a except 0.
    pow(a, P - 2)
}

// Don't change the tests
#[test]
fn powers() {
    assert_eq!(pow(2, 5), 32);
    assert_eq!(pow(22, 4), 1);
    assert_eq!(pow(7, 0), 1);
}

#[test]
fn every_number_except_zero_has_an_inverse() {
    assert_eq!(inv(3), 65);
    assert_eq!(inv(2), 49);
    for a in 1..P {
        assert_eq!(mul(a, inv(a)), 1, "a = {a}");
    }
}
