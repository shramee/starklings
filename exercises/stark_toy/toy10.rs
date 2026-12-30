// toy10: your whole STARK
//
// Goal: a prover and a verifier in one file, from trace to verdict. Write them
// again from memory, or bring over what you wrote in toy6, toy7 and toy8.
// Book: Chapters 9 to 12. "The bytes that get hashed" gives the conversation.
//
// Fill in `prove` and `verify`. The field, the polynomials, the Merkle tree, the
// transcript and each single step are ready; the order and the checks are yours.
//
// The proof is small enough to guess and reveals the secret. It is for
// learning, never for protecting anything.

// I AM NOT DONE

use stark_kit::field::{mul, sub};
use stark_kit::fri::fold_pair;
use stark_kit::merkle::{merkle_check, merkle_tree, pairs, root};
use stark_kit::poly::eval;
use stark_kit::toy::{
    cheat, commit_trace, composition, composition_at, deep, deep_table, eval_domain, evaluate_on,
    fri_layers, open_spot, outside, run, statement, AtZ, Proof, Reject, N_QUERIES,
};
use stark_kit::transcript::Transcript;

fn prove(secret: u64) -> (u64, Proof) {
    todo!()
}

fn verify(output: u64, proof: &Proof) -> Result<(), Reject> {
    todo!()
}

// Don't change the tests
#[test]
fn the_proof_from_the_book() {
    let (output, proof) = prove(3);
    assert_eq!(output, 17);
    assert_eq!(
        proof.t_root,
        "8b4ccb64e18adaef7f544258830f2ad541167d41a4c4a89259e07bc3b42ff843"
    );
    assert_eq!(
        proof.c_root,
        "36bb71abf0e0a0777675ac6f53b85360ad11d3fcac39f31f829bf01fa3b7475a"
    );
    assert_eq!((proof.tz, proof.tgz, proof.cz), (23, 75, 1));
    assert_eq!(
        proof.f1_root,
        "208cf19e2efc3c5326a495df436cde9b975423382d90d1a45115bcf8c9c8b3aa"
    );
    assert_eq!(proof.final_value, 66);
    // Spots 3 and 1.
    assert_eq!(proof.queries.len(), 2);
    assert_eq!(
        (proof.queries[0].t, proof.queries[0].c),
        ((12, 18), (73, 31))
    );
    assert_eq!(
        (proof.queries[1].t, proof.queries[1].c),
        ((85, 34), (36, 72))
    );
    assert_eq!(verify(output, &proof), Ok(()));
}

#[test]
fn the_honest_proof_is_accepted() {
    let (output, proof) = prove(3);
    assert_eq!(verify(output, &proof), Ok(()));
}

#[test]
fn the_attacks_of_chapter_12_are_rejected() {
    assert_eq!(verify(18, &cheat::false_trace()), Err(Reject::Rules));
    // These two pass the check at z. The folding catches them.
    assert!(matches!(
        verify(18, &cheat::forged_composition()),
        Err(Reject::FirstFold | Reject::SecondFold)
    ));
    assert!(matches!(
        verify(17, &cheat::lie_at_z()),
        Err(Reject::FirstFold | Reject::SecondFold)
    ));
}

#[test]
fn the_forger_and_the_wrong_output_are_rejected() {
    let (_, proof) = prove(3);
    assert!(verify(18, &proof).is_err());
    let mut short = proof.clone();
    short.queries.clear();
    assert_eq!(verify(17, &short), Err(Reject::QueryCount));
    let mut bad = proof;
    bad.queries[1].t.0 = (bad.queries[1].t.0 + 1) % 97;
    assert_eq!(verify(17, &bad), Err(Reject::MerklePath));
}
