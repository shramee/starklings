//! The toy STARK of Chapters 9 to 12, step by step. The claim: "I know a start
//! that leads to `output` after three steps of x -> x^2 + 1, modulo 97."
//!
//! The parameters are tiny, so this proves nothing to anyone, and it is not
//! zero-knowledge. It is for reading and for checking by hand.

use crate::field::{add, inv, mul, pow, sub, P};
use crate::fri::fold_pair;
use crate::merkle::{merkle_check, merkle_open, merkle_tree, pairs, root, Pair, Tree};
use crate::poly::{self, divide, eval, interpolate, shift, Poly};
use crate::transcript::Transcript;

/// 22 has order 4, so multiplying by it steps to the next row.
pub const G: u64 = 22;
/// The last row's point.
pub const LAST: u64 = 75;
/// How many spots the verifier checks. It belongs to the protocol, not the proof.
pub const N_QUERIES: usize = 2;

/// One point per row: 1, 22, 96, 75.
pub fn trace_domain() -> Vec<u64> {
    (0..4).map(|i| pow(G, i)).collect()
}

/// The 16 committed spots: the powers of 8, shifted by 5.
pub fn eval_domain() -> Vec<u64> {
    (0..16).map(|i| mul(5, pow(8, i))).collect()
}

/// Where the surprise point may come from: never a row, never a spot.
pub fn outside() -> Vec<u64> {
    let (h, d) = (trace_domain(), eval_domain());
    (1..P)
        .filter(|z| !h.contains(z) && !d.contains(z))
        .collect()
}

/// Zero on every row but the last: (X^4 - 1) / (X - 75).
pub fn z_step() -> Poly {
    divide(&[P - 1, 0, 0, 0, 1], &[sub(0, LAST), 1]).0
}

pub fn run(secret: u64) -> Vec<u64> {
    let mut rows = vec![secret % P];
    for i in 0..3 {
        rows.push(add(mul(rows[i], rows[i]), 1));
    }
    rows
}

/// The public statement as the transcript hashes it.
pub fn statement(output: u64) -> String {
    format!("('tiny-stark 856', {output})")
}

pub fn evaluate_on(f: &[u64], points: &[u64]) -> Vec<u64> {
    points.iter().map(|&x| eval(f, x)).collect()
}

/// The trace polynomial, its 16 values and their Merkle tree.
pub fn commit_trace(rows: &[u64]) -> (Poly, Vec<u64>, Tree) {
    let t = interpolate(&trace_domain(), rows);
    let values = evaluate_on(&t, &eval_domain());
    let tree = merkle_tree(&pairs(&values));
    (t, values, tree)
}

/// C = q_step + alpha * q_last, and the two remainders.
pub fn composition(t: &[u64], output: u64, alpha: u64) -> (Poly, Poly, Poly) {
    let square_plus_one = poly::add(&poly::mul(t, t), &[1]);
    let step = poly::add(&shift(t, G), &poly::scale(&square_plus_one, P - 1));
    let last = poly::add(t, &[sub(0, output)]);
    let (q_step, r_step) = divide(&step, &z_step());
    let (q_last, r_last) = divide(&last, &[sub(0, LAST), 1]);
    let c = poly::add(&q_step, &poly::scale(&q_last, alpha));
    (c, r_step, r_last)
}

/// What C(z) must be, given only t(z) and t(22z).
pub fn composition_at(z: u64, tz: u64, tgz: u64, output: u64, alpha: u64) -> u64 {
    let step = mul(sub(tgz, add(mul(tz, tz), 1)), inv(eval(&z_step(), z)));
    let last = mul(sub(tz, output), inv(sub(z, LAST)));
    add(step, mul(alpha, last))
}

/// The surprise point and the prover's three answers there.
#[derive(Clone, Copy, Debug)]
pub struct AtZ {
    pub z: u64,
    pub tz: u64,
    pub tgz: u64,
    pub cz: u64,
}

/// One value of F: the three "the answer was honest" quotients, mixed by gamma.
pub fn deep(x: u64, tx: u64, cx: u64, at: AtZ, gamma: u64) -> u64 {
    let a = mul(sub(tx, at.tz), inv(sub(x, at.z)));
    let b = mul(sub(tx, at.tgz), inv(sub(x, mul(G, at.z))));
    let c = mul(sub(cx, at.cz), inv(sub(x, at.z)));
    add(a, add(mul(gamma, b), mul(mul(gamma, gamma), c)))
}

/// F at all 16 spots.
pub fn deep_table(t_values: &[u64], c_values: &[u64], at: AtZ, gamma: u64) -> Vec<u64> {
    eval_domain()
        .iter()
        .enumerate()
        .map(|(i, &x)| deep(x, t_values[i], c_values[i], at, gamma))
        .collect()
}

/// The two folds of F: 16 values to 8, then to 4.
pub fn fri_layers(f0: &[u64], beta0: u64, beta1: u64) -> (Vec<u64>, Vec<u64>) {
    let d = eval_domain();
    let f1: Vec<u64> = (0..8)
        .map(|i| fold_pair(d[i], f0[i], f0[i + 8], beta0))
        .collect();
    let f2 = (0..4)
        .map(|i| fold_pair(mul(d[i], d[i]), f1[i], f1[i + 4], beta1))
        .collect();
    (f1, f2)
}

/// What one spot check reveals.
#[derive(Clone, Debug, PartialEq)]
pub struct Opening {
    pub t: Pair,
    pub t_path: Vec<String>,
    pub c: Pair,
    pub c_path: Vec<String>,
    pub f1: Pair,
    pub f1_path: Vec<String>,
}

/// Opens spot `i` (0 to 7) in the three committed tables.
pub fn open_spot(
    i: usize,
    t_values: &[u64],
    t_tree: &Tree,
    c_values: &[u64],
    c_tree: &Tree,
    f1: &[u64],
    f1_tree: &Tree,
) -> Opening {
    Opening {
        t: pairs(t_values)[i],
        t_path: merkle_open(t_tree, i),
        c: pairs(c_values)[i],
        c_path: merkle_open(c_tree, i),
        f1: pairs(f1)[i % 4],
        f1_path: merkle_open(f1_tree, i % 4),
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Proof {
    pub t_root: String,
    pub c_root: String,
    pub tz: u64,
    pub tgz: u64,
    pub cz: u64,
    pub f1_root: String,
    pub final_value: u64,
    pub queries: Vec<Opening>,
}

pub fn prove(secret: u64) -> (u64, Proof) {
    let rows = run(secret);
    let output = rows[3];
    (output, prove_rows(&rows, output, Cheat::None))
}

/// The ways Chapter 12 bends the prover.
#[derive(Clone, Copy, PartialEq)]
enum Cheat {
    None,
    /// Fill the C table with the formula, remainder and all.
    ForgeComposition,
    /// Keep honest tables and claim a wrong t(z).
    LieAtZ,
}

fn prove_rows(rows: &[u64], output: u64, cheat: Cheat) -> Proof {
    let mut tr = Transcript::new(&statement(output));
    let d = eval_domain();

    let (t, t_values, t_tree) = commit_trace(rows);
    tr.say(&root(&t_tree));

    let alpha = tr.draw(P);
    let c = composition(&t, output, alpha).0;
    let c_values = if cheat == Cheat::ForgeComposition {
        d.iter()
            .map(|&x| composition_at(x, eval(&t, x), eval(&t, mul(G, x)), output, alpha))
            .collect()
    } else {
        evaluate_on(&c, &d)
    };
    let c_tree = merkle_tree(&pairs(&c_values));
    tr.say(&root(&c_tree));

    let outside = outside();
    let z = outside[tr.draw(outside.len() as u64) as usize];
    let lie = u64::from(cheat == Cheat::LieAtZ);
    let (tz, tgz) = (add(eval(&t, z), lie), eval(&t, mul(G, z)));
    let cz = if cheat == Cheat::None {
        eval(&c, z)
    } else {
        composition_at(z, tz, tgz, output, alpha)
    };
    tr.say(&format!("({tz}, {tgz}, {cz})"));

    let gamma = tr.draw(P);
    let at = AtZ { z, tz, tgz, cz };
    let f0 = deep_table(&t_values, &c_values, at, gamma);
    let beta0 = tr.draw(P);
    let f1 = fri_layers(&f0, beta0, 0).0;
    let f1_tree = merkle_tree(&pairs(&f1));
    tr.say(&root(&f1_tree));
    let beta1 = tr.draw(P);
    let final_value = fri_layers(&f0, beta0, beta1).1[0];
    tr.say(&final_value.to_string());

    let queries = (0..N_QUERIES)
        .map(|_| {
            let i = tr.draw(8) as usize;
            open_spot(i, &t_values, &t_tree, &c_values, &c_tree, &f1, &f1_tree)
        })
        .collect();
    Proof {
        t_root: root(&t_tree),
        c_root: root(&c_tree),
        tz,
        tgz,
        cz,
        f1_root: root(&f1_tree),
        final_value,
        queries,
    }
}

/// Every die, recomputed by the verifier from the proof.
#[derive(Debug, PartialEq)]
pub struct Dice {
    pub alpha: u64,
    pub z: u64,
    pub gamma: u64,
    pub beta0: u64,
    pub beta1: u64,
    pub spots: Vec<usize>,
}

pub fn replay(output: u64, proof: &Proof) -> Dice {
    let mut tr = Transcript::new(&statement(output));
    tr.say(&proof.t_root);
    let alpha = tr.draw(P);
    tr.say(&proof.c_root);
    let outside = outside();
    let z = outside[tr.draw(outside.len() as u64) as usize];
    tr.say(&format!("({}, {}, {})", proof.tz, proof.tgz, proof.cz));
    let gamma = tr.draw(P);
    let beta0 = tr.draw(P);
    tr.say(&proof.f1_root);
    let beta1 = tr.draw(P);
    tr.say(&proof.final_value.to_string());
    let spots = (0..N_QUERIES).map(|_| tr.draw(8) as usize).collect();
    Dice {
        alpha,
        z,
        gamma,
        beta0,
        beta1,
        spots,
    }
}

#[derive(Debug, PartialEq)]
pub enum Reject {
    /// The rules do not hold at z.
    Rules,
    QueryCount,
    MerklePath,
    FirstFold,
    SecondFold,
}

/// Do the answers at z obey the rules?
pub fn check_surprise(output: u64, proof: &Proof, dice: &Dice) -> bool {
    proof.cz == composition_at(dice.z, proof.tz, proof.tgz, output, dice.alpha)
}

/// One spot check: the paths, then both folds.
pub fn check_spot(proof: &Proof, dice: &Dice, i: usize, q: &Opening) -> Result<(), Reject> {
    let paths_hold = merkle_check(&proof.t_root, i, q.t, &q.t_path)
        && merkle_check(&proof.c_root, i, q.c, &q.c_path)
        && merkle_check(&proof.f1_root, i % 4, q.f1, &q.f1_path);
    if !paths_hold {
        return Err(Reject::MerklePath);
    }
    let at = AtZ {
        z: dice.z,
        tz: proof.tz,
        tgz: proof.tgz,
        cz: proof.cz,
    };
    let d = eval_domain();
    let x = d[i];
    let here = deep(x, q.t.0, q.c.0, at, dice.gamma);
    let there = deep(P - x, q.t.1, q.c.1, at, dice.gamma);
    let in_layer_1 = if i < 4 { q.f1.0 } else { q.f1.1 };
    if fold_pair(x, here, there, dice.beta0) != in_layer_1 {
        return Err(Reject::FirstFold);
    }
    let x2 = mul(d[i % 4], d[i % 4]);
    if fold_pair(x2, q.f1.0, q.f1.1, dice.beta1) != proof.final_value {
        return Err(Reject::SecondFold);
    }
    Ok(())
}

pub fn verify(output: u64, proof: &Proof) -> Result<(), Reject> {
    if proof.queries.len() != N_QUERIES {
        return Err(Reject::QueryCount);
    }
    verify_without_count_check(output, proof)
}

/// A careless verifier: it checks whatever openings it is handed. Unsafe!
pub fn verify_without_count_check(output: u64, proof: &Proof) -> Result<(), Reject> {
    let dice = replay(output, proof);
    if !check_surprise(output, proof, &dice) {
        return Err(Reject::Rules);
    }
    for (&i, q) in dice.spots.iter().zip(&proof.queries) {
        check_spot(proof, &dice, i, q)?;
    }
    Ok(())
}

/// Forged proofs of the false claim "the output is 18" (Chapter 12).
pub mod cheat {
    use super::{prove_rows, run, Cheat, Proof};

    /// A false trace, divided anyway: the remainder is thrown away.
    pub fn false_trace() -> Proof {
        prove_rows(&[3, 10, 4, 18], 18, Cheat::None)
    }

    /// A C table that passes the surprise check but has a high degree.
    pub fn forged_composition() -> Proof {
        prove_rows(&[3, 10, 4, 18], 18, Cheat::ForgeComposition)
    }

    /// Honest trace of secret 3 (output 17) with a wrong t(z).
    pub fn lie_at_z() -> Proof {
        prove_rows(&run(3), 17, Cheat::LieAtZ)
    }
}
