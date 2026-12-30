// stwo7: a verifier that trusts nothing
//
// Goal: the whole verifier. Everything comes from the verifier except the proof:
// the rules, the output, the preprocessed column and the settings. The proof
// states its own settings in `proof.config`; never use them.
// Book: Chapters 17 and 18.
//
//
// 1. Check `proof.commitments[0]` against `trusted_preprocessed_root()`.
// 2. `let component = component(SquarePlusOne { output });`
// 3. A channel from `start_transcript(config(), output)`.
// 4. `CommitmentSchemeVerifier::<Blake2sM31MerkleChannel>::new(config())`.
// 5. `let sizes = component.trace_log_degree_bounds();` then, for trees 0 and 1,
//    `scheme.commit(proof.commitments[i], &sizes[i], channel);`
// 6. `stwo::core::verifier::verify(&[&component], channel, &mut scheme, proof)`,
//    with the error turned into a String.
//
// What it proves: someone knew a start that gives `output` after three steps.
// It does not hide that start: Stwo has no zero-knowledge.

use num_traits::One;
use stwo::core::air::Component;
use stwo::core::fields::m31::BaseField;
use stwo::core::fields::qm31::SecureField;
use stwo::core::fri::FriConfig;
use stwo::core::pcs::{CommitmentSchemeVerifier, PcsConfig};
use stwo::core::vcs_lifted::blake2_merkle::Blake2sM31MerkleChannel;
use stwo::core::verifier::verify as stwo_verify;
use stwo_kit::{
    component, config, is_last_rows, prove_columns, prove_rows, prove_secret, run_three_steps,
    start_transcript, to_column, trusted_preprocessed_root, Proof, SquarePlusOne,
};

fn verify(output: BaseField, proof: Proof) -> Result<(), String> {
    if proof.commitments[0] != trusted_preprocessed_root() {
        return Err("preprocessed columns are not the agreed ones".into());
    }
    let component = component(SquarePlusOne { output });
    let channel = &mut start_transcript(config(), output);
    let mut scheme = CommitmentSchemeVerifier::<Blake2sM31MerkleChannel>::new(config());
    let sizes = component.trace_log_degree_bounds();
    scheme.commit(proof.commitments[0], &sizes[0], channel);
    scheme.commit(proof.commitments[1], &sizes[1], channel);
    stwo_verify(&[&component], channel, &mut scheme, proof).map_err(|e| e.to_string())
}

// Don't change the tests
#[test]
fn an_honest_proof_is_accepted() {
    let (output, proof) = prove_secret(3);
    assert_eq!(output.0, 10202);
    assert_eq!(verify(output, proof), Ok(()));
}

#[test]
fn another_output_is_rejected() {
    let (output, proof) = prove_secret(3);
    assert!(verify(output + BaseField::one(), proof).is_err());
}

#[test]
fn a_forged_selector_is_rejected() {
    let lie = BaseField::from(42);
    let forged = prove_rows(vec![BaseField::one(); 16], vec![lie; 16], lie).unwrap();
    assert!(verify(lie, forged).is_err());
}

#[test]
fn the_provers_weak_settings_are_rejected() {
    let weak = PcsConfig {
        pow_bits: 0,
        fri_config: FriConfig::new(0, 2, 1, 1),
        lifting_log_size: None,
    };
    let output = BaseField::from(10202);
    let trace = to_column(run_three_steps(3));
    let is_last = to_column(is_last_rows());
    let proof = prove_columns(weak, SquarePlusOne { output }, is_last, trace, output).unwrap();
    assert!(verify(output, proof).is_err());
}

#[test]
fn tampered_proofs_are_rejected() {
    let (output, honest) = prove_secret(3);
    let tamper: [(&str, fn(&mut Proof)); 5] = [
        ("trace commitment", |p| {
            p.0.commitments[1] = p.0.commitments[0];
        }),
        ("value at the surprise point", |p| {
            p.0.sampled_values[1][0][0] += SecureField::from(BaseField::one());
        }),
        ("queried value", |p| {
            p.0.queried_values[1][0][0] += BaseField::one();
        }),
        ("proof of work", |p| p.0.proof_of_work += 1),
        ("folded layer", |p| {
            p.0.fri_proof.first_layer.commitment = p.0.commitments[0];
        }),
    ];
    for (what, change) in tamper {
        let mut proof = honest.clone();
        change(&mut proof);
        assert!(verify(output, proof).is_err(), "accepted a changed {what}");
    }
}
