// toy6: your prover
//
// Goal: put the steps in order, with Fiat-Shamir between them. Every die must
// come after the messages it depends on.
// Book: Chapter 8, and "Proving, step by step" in Chapter 10 ("The bytes that
// get hashed" lists the whole conversation).
//
// Fill in `prove`. Every step you need is ready:
//
//   commit_trace(&rows)                  -> (t, t_values, t_tree)
//   composition(&t, output, alpha)       -> (c, remainder, remainder)
//   evaluate_on(&c, &points)             -> values
//   deep_table(&t_values, &c_values, at, gamma) -> f0
//   fri_layers(&f0, beta0, beta1)        -> (f1, f2)
//   open_spot(i, &t_values, &t_tree, &c_values, &c_tree, &f1, &f1_tree)
//
// The conversation, after Transcript::new(&statement(output)):
//
//   say root of t        draw alpha = draw(97)
//   say root of C        draw z = outside()[draw(number of choices)]
//   say "(tz, tgz, cz)"  draw gamma, then beta0, both draw(97)
//   say root of f1       draw beta1 = draw(97)
//   say final value      draw two spots, each draw(8)
//
// f1 depends on beta0 only, so you can call fri_layers with any beta1 to get it.

// I AM NOT DONE

use stark_kit::field::mul;
use stark_kit::merkle::{merkle_tree, pairs, root};
use stark_kit::poly::eval;
use stark_kit::toy::{
    commit_trace, composition, deep_table, eval_domain, evaluate_on, fri_layers, open_spot,
    outside, run, statement, AtZ, Proof, N_QUERIES,
};
use stark_kit::transcript::Transcript;

/// Returns the public output and the proof.
fn prove(secret: u64) -> (u64, Proof) {
    let rows = run(secret);
    let output = rows[3];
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
    assert_eq!(stark_kit::toy::verify(output, &proof), Ok(()));
}
