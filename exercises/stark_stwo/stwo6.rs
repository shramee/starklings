// stwo6: pin the preprocessed column
//
// Goal: the verifier must know the `is_last` column itself. If it takes the
// root from the proof, the prover chooses the rules.
// Book: "Trusting the prover's selector" in Chapter 18.
//
// Fill in `verify`: reject a proof whose preprocessed root,
// `proof.commitments[0]`, differs from `trusted_preprocessed_root()`, and pass
// every other proof on to `verify_any_selector`.

// I AM NOT DONE

use num_traits::One;
use stwo::core::fields::m31::BaseField;
// `verify_any_selector` checks everything except where column 0 came from.
use stwo_kit::{
    prove_rows, prove_secret, run, trusted_preprocessed_root, verify_any_selector, Proof,
    SquarePlusOne,
};

fn verify(output: BaseField, proof: Proof) -> Result<(), String> {
    todo!()
}

// Don't change the tests
#[test]
fn an_honest_proof_is_accepted() {
    let (output, proof) = prove_secret(3);
    assert_eq!(verify(output, proof), Ok(()));
}

#[test]
fn a_forged_selector_is_rejected() {
    // is_last = 1 everywhere switches the step rule off, and a column of 42s
    // then "outputs" 42 with no secret at all.
    let lie = BaseField::from(42);
    let forged = prove_rows(vec![BaseField::one(); 16], vec![lie; 16], lie).unwrap();
    let careless = verify_any_selector(SquarePlusOne { output: lie }, lie, forged.clone());
    assert_eq!(careless, Ok(()), "the attack itself");
    assert!(verify(lie, forged).is_err());
}

#[test]
fn a_proof_of_15_steps_is_rejected() {
    let mut is_last = vec![BaseField::from(0); 16];
    is_last[15] = BaseField::one();
    let rows = run(3, 16);
    let output = rows[15];
    let proof = prove_rows(is_last, rows, output).unwrap();
    assert!(verify(output, proof).is_err());
}
