// toy4: back up the answers
//
// Goal: compute one value of F, which mixes three "that answer was honest"
// quotients. F has low degree only if t(z), t(22z) and C(z) are right.
// Book: Chapter 6, and "Build F" in Chapter 10.
//
//     F(x) = (t(x) - tz) / (x - z)
//          + gamma   * (t(x) - tgz) / (x - 22z)
//          + gamma^2 * (C(x) - cz)  / (x - z)

use stark_kit::field::{add, inv, mul, sub};
use stark_kit::poly::interpolate;
// `AtZ` holds the surprise point z and the answers tz, tgz, cz.
use stark_kit::toy::{commit_trace, eval_domain, evaluate_on, AtZ};

/// F at the spot x, from tx = t(x) and cx = C(x).
fn deep(x: u64, tx: u64, cx: u64, at: AtZ, gamma: u64) -> u64 {
    let a = mul(sub(tx, at.tz), inv(sub(x, at.z)));
    let b = mul(sub(tx, at.tgz), inv(sub(x, mul(22, at.z))));
    let c = mul(sub(cx, at.cz), inv(sub(x, at.z)));
    add(a, add(mul(gamma, b), mul(mul(gamma, gamma), c)))
}

// Don't change the tests
fn table(at: AtZ) -> Vec<u64> {
    let (_, t_values, _) = commit_trace(&[3, 10, 4, 17]);
    let c_values = evaluate_on(&[31, 86, 51, 8], &eval_domain());
    eval_domain()
        .iter()
        .enumerate()
        .map(|(i, &x)| deep(x, t_values[i], c_values[i], at, 2))
        .collect()
}

const HONEST: AtZ = AtZ {
    z: 9,
    tz: 23,
    tgz: 75,
    cz: 1,
};

#[test]
fn the_table_from_the_book() {
    assert_eq!(
        table(HONEST),
        vec![27, 70, 55, 45, 21, 18, 62, 13, 50, 60, 72, 84, 42, 89, 48, 95]
    );
    assert_eq!(
        interpolate(&eval_domain(), &table(HONEST)),
        vec![35, 85, 37]
    );
}

#[test]
fn a_wrong_answer_ruins_the_degree() {
    let lie = AtZ { tz: 24, ..HONEST };
    assert!(interpolate(&eval_domain(), &table(lie)).len() > 4);
}
