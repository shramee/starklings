// toy6: your prover
//
// Goal: put the steps in order, with Fiat-Shamir between them. Every die must
// come after the messages it depends on.
// Book: Chapter 8, and "Proving, step by step" in Chapter 10 ("The bytes that
// get hashed" lists the whole conversation).
//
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
    let mut tr = Transcript::new(&statement(output));

    let (t, t_values, t_tree) = commit_trace(&rows);
    tr.say(&root(&t_tree));

    let alpha = tr.draw(97);
    let c = composition(&t, output, alpha).0;
    let c_values = evaluate_on(&c, &eval_domain());
    let c_tree = merkle_tree(&pairs(&c_values));
    tr.say(&root(&c_tree));

    let choices = outside();
    let z = choices[tr.draw(choices.len() as u64) as usize];
    let (tz, tgz, cz) = (eval(&t, z), eval(&t, mul(22, z)), eval(&c, z));
    tr.say(&format!("({tz}, {tgz}, {cz})"));

    let gamma = tr.draw(97);
    let f0 = deep_table(&t_values, &c_values, AtZ { z, tz, tgz, cz }, gamma);
    let beta0 = tr.draw(97);
    let f1 = fri_layers(&f0, beta0, 0).0;
    let f1_tree = merkle_tree(&pairs(&f1));
    tr.say(&root(&f1_tree));
    let beta1 = tr.draw(97);
    let final_value = fri_layers(&f0, beta0, beta1).1[0];
    tr.say(&final_value.to_string());

    let queries = (0..N_QUERIES)
        .map(|_| {
            let i = tr.draw(8) as usize;
            open_spot(i, &t_values, &t_tree, &c_values, &c_tree, &f1, &f1_tree)
        })
        .collect();
    let proof = Proof {
        t_root: root(&t_tree),
        c_root: root(&c_tree),
        tz,
        tgz,
        cz,
        f1_root: root(&f1_tree),
        final_value,
        queries,
    };
    (output, proof)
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
