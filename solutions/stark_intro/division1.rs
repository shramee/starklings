// division1: "zero here" means "divides cleanly"
//
// Goal: divide a polynomial p by (X - a).
// Book: Chapter 4, Rules become a division.
//
//     p(X) = (X - a) * q(X) + r,   and r = p(a)

use stark_kit::field::{add, mul, sub, P};
use stark_kit::poly::{self, eval, trim, Poly};

/// Returns (q, r). `p` has at least one coefficient.
fn divide_by_root(p: &[u64], a: u64) -> (Poly, u64) {
    // Synthetic division: walk from the highest coefficient down with
    // carry = carry * a + coefficient. Every carry is a coefficient of q
    // (highest first), and the very last one is the remainder.
    let mut carry = 0;
    let mut q = Poly::new();
    for &c in p.iter().rev() {
        carry = add(mul(carry, a), c);
        q.push(carry);
    }
    let r = q.pop().unwrap();
    q.reverse();
    (q, r)
}

// Don't change the tests
#[test]
fn the_remainder_is_the_value_at_a() {
    let p = [57, 14, 92, 34];
    for a in 0..P {
        let (q, r) = divide_by_root(&p, a);
        assert_eq!(r, eval(&p, a), "a = {a}");
        let back = poly::add(&poly::mul(&q, &[sub(0, a), 1]), &[r]);
        assert_eq!(back, trim(&p), "a = {a}");
    }
}

#[test]
fn a_root_divides_cleanly() {
    // t(X) - 17 is zero at 75, the last row.
    let (_, r) = divide_by_root(&[57 + 97 - 17, 14, 92, 34], 75);
    assert_eq!(r, 0);
}
