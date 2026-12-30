// toy10: your whole STARK
//
// Goal: a prover and a verifier in one file, from trace to verdict. Write them
// again from memory, or bring over what you wrote in toy6, toy7 and toy8.
// Book: Chapters 9 to 12. "The bytes that get hashed" gives the conversation.
//
//
// The proof is small enough to guess and reveals the secret. It is for
// learning, never for protecting anything.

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

fn verify(output: u64, proof: &Proof) -> Result<(), Reject> {
    let mut tr = Transcript::new(&statement(output));
    tr.say(&proof.t_root);
    let alpha = tr.draw(97);
    tr.say(&proof.c_root);
    let choices = outside();
    let z = choices[tr.draw(choices.len() as u64) as usize];
    let (tz, tgz, cz) = (proof.tz, proof.tgz, proof.cz);
    tr.say(&format!("({tz}, {tgz}, {cz})"));
    let gamma = tr.draw(97);
    let beta0 = tr.draw(97);
    tr.say(&proof.f1_root);
    let beta1 = tr.draw(97);
    tr.say(&proof.final_value.to_string());
    if cz != composition_at(z, tz, tgz, output, alpha) {
        return Err(Reject::Rules);
    }
    if proof.queries.len() != N_QUERIES {
        return Err(Reject::QueryCount);
    }
    let at = AtZ { z, tz, tgz, cz };
    let d = eval_domain();
    for q in &proof.queries {
        let i = tr.draw(8) as usize;
        if !(merkle_check(&proof.t_root, i, q.t, &q.t_path)
            && merkle_check(&proof.c_root, i, q.c, &q.c_path)
            && merkle_check(&proof.f1_root, i % 4, q.f1, &q.f1_path))
        {
            return Err(Reject::MerklePath);
        }
        let x = d[i];
        let here = deep(x, q.t.0, q.c.0, at, gamma);
        let there = deep(sub(0, x), q.t.1, q.c.1, at, gamma);
        let in_layer_1 = if i < 4 { q.f1.0 } else { q.f1.1 };
        if fold_pair(x, here, there, beta0) != in_layer_1 {
            return Err(Reject::FirstFold);
        }
        let x2 = mul(d[i % 4], d[i % 4]);
        if fold_pair(x2, q.f1.0, q.f1.1, beta1) != proof.final_value {
            return Err(Reject::SecondFold);
        }
    }
    Ok(())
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
