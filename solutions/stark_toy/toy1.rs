// toy1: commit to the trace
//
// Goal: the prover's first message. Turn the rows into a polynomial, evaluate
// it at the 16 spots and commit to those values.
// Book: Chapter 10, "Commit to the trace".

use stark_kit::merkle::{merkle_tree, pairs, root};
use stark_kit::poly::{eval, interpolate};
// The trace domain (4 row points) and the evaluation domain (16 spots).
use stark_kit::toy::{eval_domain, trace_domain};

/// Returns the 16 values of t and the root of their Merkle tree.
/// Each leaf holds a pair: the values at spots i and i + 8.
fn commit_trace(rows: &[u64]) -> (Vec<u64>, String) {
    // interpolate, eval at every spot, pairs, merkle_tree, root.
    let t = interpolate(&trace_domain(), rows);
    let values: Vec<u64> = eval_domain().iter().map(|&x| eval(&t, x)).collect();
    let tree = merkle_tree(&pairs(&values));
    (values, root(&tree))
}

// Don't change the tests
#[test]
fn the_commitment_from_the_book() {
    let (values, root) = commit_trace(&[3, 10, 4, 17]);
    assert_eq!(
        values,
        vec![81, 85, 14, 12, 81, 29, 14, 2, 74, 34, 32, 18, 89, 80, 71, 2]
    );
    assert_eq!(
        root,
        "8b4ccb64e18adaef7f544258830f2ad541167d41a4c4a89259e07bc3b42ff843"
    );
}
