// toy8: the verifier, part 2
//
// Goal: the spot checks, which prove the committed tables really fold to the
// final value. With them your verifier is complete.
// Book: Chapter 11, and the three attacks of Chapter 12.
//
//
// 1. The proof holds exactly N_QUERIES openings. The verifier decides that
//    number, never the proof.
// 2. For each opening q, at spot i = dice.spots[..] (x = eval_domain()[i]):
//    - Merkle paths: q.t under proof.t_root and q.c under proof.c_root at i,
//      q.f1 under proof.f1_root at i % 4.
//    - F at x and at -x, with `deep`, from q.t.0, q.c.0 and q.t.1, q.c.1.
//    - Fold them with beta0. The result is q.f1.0 if i < 4, else q.f1.1.
//    - Fold q.f1 with beta1 at the point (eval_domain()[i % 4])^2. The result
//      is proof.final_value.

use stark_kit::field::{mul, sub};
use stark_kit::fri::fold_pair;
use stark_kit::merkle::merkle_check;
use stark_kit::toy::{
    cheat, check_surprise, deep, eval_domain, prove, replay, AtZ, Proof, Reject, N_QUERIES,
};

fn verify(output: u64, proof: &Proof) -> Result<(), Reject> {
    let dice = replay(output, proof);
    if !check_surprise(output, proof, &dice) {
        return Err(Reject::Rules);
    }
    // Return Err(Reject::QueryCount), Err(Reject::MerklePath),
    // Err(Reject::FirstFold) or Err(Reject::SecondFold).
    if proof.queries.len() != N_QUERIES {
        return Err(Reject::QueryCount);
    }
    let at = AtZ {
        z: dice.z,
        tz: proof.tz,
        tgz: proof.tgz,
        cz: proof.cz,
    };
    let d = eval_domain();
    for (&i, q) in dice.spots.iter().zip(&proof.queries) {
        if !(merkle_check(&proof.t_root, i, q.t, &q.t_path)
            && merkle_check(&proof.c_root, i, q.c, &q.c_path)
            && merkle_check(&proof.f1_root, i % 4, q.f1, &q.f1_path))
        {
            return Err(Reject::MerklePath);
        }
        let x = d[i];
        let here = deep(x, q.t.0, q.c.0, at, dice.gamma);
        let there = deep(sub(0, x), q.t.1, q.c.1, at, dice.gamma);
        let in_layer_1 = if i < 4 { q.f1.0 } else { q.f1.1 };
        if fold_pair(x, here, there, dice.beta0) != in_layer_1 {
            return Err(Reject::FirstFold);
        }
        let x2 = mul(d[i % 4], d[i % 4]);
        if fold_pair(x2, q.f1.0, q.f1.1, dice.beta1) != proof.final_value {
            return Err(Reject::SecondFold);
        }
    }
    Ok(())
}

// Don't change the tests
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
fn a_changed_opening_is_rejected() {
    let (output, proof) = prove(3);
    for spot in 0..2 {
        let mut bad = proof.clone();
        bad.queries[spot].t.0 = (bad.queries[spot].t.0 + 1) % 97;
        assert_eq!(verify(output, &bad), Err(Reject::MerklePath));
        let mut bad = proof.clone();
        bad.queries[spot].c_path.swap(0, 1);
        assert_eq!(verify(output, &bad), Err(Reject::MerklePath));
        let mut bad = proof.clone();
        bad.queries[spot].f1.1 = (bad.queries[spot].f1.1 + 1) % 97;
        assert_eq!(verify(output, &bad), Err(Reject::MerklePath));
    }
}

#[test]
fn the_number_of_queries_is_fixed() {
    let (output, proof) = prove(3);
    for keep in [0, 1] {
        let mut short = proof.clone();
        short.queries.truncate(keep);
        assert_eq!(verify(output, &short), Err(Reject::QueryCount));
    }
}
