// stwo5: prove
//
// Goal: commit to the two columns and let Stwo do the rest.
// Book: "Proving and verifying" in Chapter 17.
//
//
// 1. A `CommitmentSchemeProver::<SimdBackend, Blake2sM31MerkleChannel>::new(config(), &twiddles)`.
// 2. A channel from `start_transcript(config(), output)`.
// 3. Two trees, each with one column from `to_column`: tree 0 is `is_last`,
//    tree 1 is the trace. For each: `let mut tree = scheme.tree_builder();`,
//    `tree.extend_evals(vec![column]);`, `tree.commit(channel);`
// 4. `prove(&[&component(SquarePlusOne { output })], channel, scheme)`.
//    It returns an error for a broken trace: turn that into None with `.ok()`.

use num_traits::One;
use stwo::core::fields::m31::BaseField;
use stwo::core::poly::circle::CanonicCoset;
use stwo::core::vcs_lifted::blake2_merkle::Blake2sM31MerkleChannel;
use stwo::prover::backend::simd::SimdBackend;
use stwo::prover::poly::circle::PolyOps;
use stwo::prover::{prove, CommitmentSchemeProver};
use stwo_kit::{
    component, config, is_last_rows, run_three_steps, start_transcript, to_column, verify_proof,
    Proof, SquarePlusOne, LOG_ROWS,
};

fn prove_rows(is_last: Vec<BaseField>, rows: Vec<BaseField>, output: BaseField) -> Option<Proof> {
    // Precomputed values for Stwo's Fourier transforms, large enough for the
    // extended columns.
    let twiddles = SimdBackend::precompute_twiddles(
        CanonicCoset::new(LOG_ROWS + 1 + config().fri_config.log_blowup_factor)
            .circle_domain()
            .half_coset,
    );
    let channel = &mut start_transcript(config(), output);
    let mut scheme =
        CommitmentSchemeProver::<SimdBackend, Blake2sM31MerkleChannel>::new(config(), &twiddles);
    for column in [to_column(is_last), to_column(rows)] {
        let mut tree = scheme.tree_builder();
        tree.extend_evals(vec![column]);
        tree.commit(channel);
    }
    prove(&[&component(SquarePlusOne { output })], channel, scheme).ok()
}

// Don't change the tests
#[test]
fn secret_3_gives_10202() {
    let rows = run_three_steps(3);
    let output = rows[3];
    assert_eq!(output.0, 10202);
    let proof = prove_rows(is_last_rows(), rows, output).expect("honest trace");
    assert_eq!(verify_proof(output, proof), Ok(()));
}

#[test]
fn a_bent_trace_cannot_be_proved() {
    let mut rows = run_three_steps(3);
    let output = rows[3];
    rows[6] += BaseField::one();
    assert!(prove_rows(is_last_rows(), rows, output).is_none());
}
