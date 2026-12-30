// toy3: the surprise question
//
// Goal: compute what C(z) must be from t(z) and t(22z) alone. The verifier
// does this to check every step of the program with one comparison.
// Book: Chapter 6, and "Verifying by hand" in Chapter 11.

use stark_kit::field::{add, inv, mul, sub};
use stark_kit::poly::{eval, interpolate};
use stark_kit::toy::{composition, outside, trace_domain, z_step};

/// (tgz - tz^2 - 1) / Z_step(z)  +  alpha * (tz - output) / (z - 75)
fn composition_at(z: u64, tz: u64, tgz: u64, output: u64, alpha: u64) -> u64 {
    // Dividing is multiplying by `inv`. eval(&z_step(), z) is Z_step(z).
    let step = mul(sub(tgz, add(mul(tz, tz), 1)), inv(eval(&z_step(), z)));
    let last = mul(sub(tz, output), inv(sub(z, 75)));
    add(step, mul(alpha, last))
}

// Don't change the tests
#[test]
fn the_check_at_9() {
    assert_eq!(composition_at(9, 23, 75, 17, 12), 1);
}

#[test]
fn it_agrees_with_c_everywhere_the_verifier_may_look() {
    let t = interpolate(&trace_domain(), &[3, 10, 4, 17]);
    let c = composition(&t, 17, 12).0;
    for z in outside() {
        let (tz, tgz) = (eval(&t, z), eval(&t, mul(22, z)));
        assert_eq!(composition_at(z, tz, tgz, 17, 12), eval(&c, z), "z = {z}");
        assert_ne!(composition_at(z, tz, tgz, 18, 12), eval(&c, z), "z = {z}");
    }
}
