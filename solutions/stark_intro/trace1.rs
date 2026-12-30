// trace1: a program becomes a table
//
// Goal: write the trace of the program, then check it against its two rules.
// Book: Chapter 2, A program becomes a table.
//
//     x = secret
//     repeat 3 times:
//         x = x * x + 1     (modulo 97)
//     output x

use stark_kit::field::{add, mul};

/// One row per step: the secret first, the output last.
fn run(secret: u64) -> Vec<u64> {
    let mut rows = vec![secret];
    for i in 0..3 {
        rows.push(add(mul(rows[i], rows[i]), 1));
    }
    rows
}

/// Step rule: next = now^2 + 1 on every row but the last.
/// Boundary rule: the last row holds `output`.
fn is_valid(rows: &[u64], output: u64) -> bool {
    // `rows.windows(2)` walks over neighbouring rows.
    let steps = rows.windows(2).all(|w| w[1] == add(mul(w[0], w[0]), 1));
    steps && rows.last() == Some(&output)
}

// Don't change the tests
#[test]
fn the_trace_of_secret_3() {
    assert_eq!(run(3), vec![3, 10, 4, 17]);
}

#[test]
fn only_a_real_run_is_valid() {
    assert!(is_valid(&[3, 10, 4, 17], 17));
    assert!(!is_valid(&[3, 10, 4, 18], 18), "the last step is wrong");
    assert!(!is_valid(&[3, 11, 4, 17], 17), "a middle row is wrong");
    assert!(!is_valid(&[3, 10, 4, 17], 18), "the output is wrong");
}
