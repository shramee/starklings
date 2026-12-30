//! Folding (Chapter 7).

use crate::field::{add, inv, mul, sub};

/// From f(x) and f(-x) to the folded value at x^2.
pub fn fold_pair(x: u64, fx: u64, fnx: u64, beta: u64) -> u64 {
    let even = mul(add(fx, fnx), inv(2));
    let odd = mul(sub(fx, fnx), inv(mul(2, x)));
    add(even, mul(beta, odd))
}
