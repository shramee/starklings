// stwo1: the trace in Stwo
//
// Goal: build the two columns of the claim "three steps of x -> x^2 + 1".
// The backend wants 16 rows, so the four-row run is laid down four times, and
// the column `is_last` marks the last row of each copy.
//
//     row      0   1    2      3    4 to 15
//     trace    3  10  101  10202    rows 0 to 3, three more times
//     is_last  0   0    0      1    0, 0, 0, 1, three more times
//
// Stwo stores a column in its own order, not in time order.
// Book: Chapters 15 and 16, "The toy's own claim" in Chapter 17.

use num_traits::{One, Zero};
use stwo::core::fields::m31::BaseField;
use stwo::core::fields::FieldExpOps;
use stwo::core::poly::circle::CanonicCoset;
use stwo::core::utils::bit_reverse_coset_to_circle_domain_order;
use stwo::prover::backend::simd::column::BaseColumn;
use stwo::prover::poly::circle::CircleEvaluation;
use stwo_kit::{config, prove_columns, verify_proof, Column, SquarePlusOne, LOG_ROWS};

/// The 16 rows of the trace.
fn run_three_steps(secret: u32) -> Vec<BaseField> {
    // BaseField::from(secret), x.square() and BaseField::one() are all you need.
    let mut x = BaseField::from(secret);
    let mut rows = Vec::new();
    for _ in 0..4 {
        rows.push(x);
        x = x.square() + BaseField::one();
    }
    rows.repeat(4)
}

/// The 16 rows of the selector.
fn is_last_rows() -> Vec<BaseField> {
    [0u32, 0, 0, 1].map(BaseField::from).repeat(4)
}

/// Rows in time order in, a column in Stwo's order out.
fn to_column(mut rows: Vec<BaseField>) -> Column {
    // Reorder `rows` in place with bit_reverse_coset_to_circle_domain_order,
    // then CircleEvaluation::new(domain, BaseColumn::from_iter(rows)), where
    // the domain is CanonicCoset::new(LOG_ROWS).circle_domain().
    bit_reverse_coset_to_circle_domain_order(&mut rows);
    let domain = CanonicCoset::new(LOG_ROWS).circle_domain();
    CircleEvaluation::new(domain, BaseColumn::from_iter(rows))
}

// Don't change the tests
#[test]
fn the_rows() {
    let rows: Vec<u32> = run_three_steps(3).iter().map(|x| x.0).collect();
    assert_eq!(rows.len(), 16);
    for copy in rows.chunks(4) {
        assert_eq!(copy, [3, 10, 101, 10202]);
    }
    assert_eq!(rows[3] % 97, 17, "the toy's output, before wrapping at 97");
    let marked: Vec<usize> = (0..16).filter(|&i| is_last_rows()[i].0 == 1).collect();
    assert_eq!(marked, [3, 7, 11, 15]);
}

#[test]
fn stwo_accepts_the_columns() {
    let output = BaseField::from(10202);
    let rules = SquarePlusOne { output };
    let is_last = to_column(is_last_rows());
    let trace = to_column(run_three_steps(3));
    let proof = prove_columns(config(), rules, is_last, trace, output)
        .expect("a rule is broken: is the storage order right?");
    assert_eq!(verify_proof(output, proof), Ok(()));
}
