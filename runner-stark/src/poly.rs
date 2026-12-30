//! A polynomial is a list of coefficients, constant term first: [7, 0, 2] is 7 + 2X^2.
//! Results are trimmed, so the zero polynomial is the empty list.

use crate::field;

pub type Poly = Vec<u64>;

/// Drops the zero coefficients at the top.
pub fn trim(f: &[u64]) -> Poly {
    let mut f: Poly = f.iter().map(|c| c % field::P).collect();
    while f.last() == Some(&0) {
        f.pop();
    }
    f
}

/// f(x), by Horner's rule.
pub fn eval(f: &[u64], x: u64) -> u64 {
    f.iter()
        .rev()
        .fold(0, |total, &c| field::add(field::mul(total, x), c))
}

pub fn add(f: &[u64], g: &[u64]) -> Poly {
    let at = |p: &[u64], i: usize| p.get(i).copied().unwrap_or(0);
    let sum: Poly = (0..f.len().max(g.len()))
        .map(|i| field::add(at(f, i), at(g, i)))
        .collect();
    trim(&sum)
}

pub fn scale(f: &[u64], k: u64) -> Poly {
    let scaled: Poly = f.iter().map(|&c| field::mul(c, k)).collect();
    trim(&scaled)
}

pub fn mul(f: &[u64], g: &[u64]) -> Poly {
    let mut out = vec![0; (f.len() + g.len()).saturating_sub(1)];
    for (i, &a) in f.iter().enumerate() {
        for (j, &b) in g.iter().enumerate() {
            out[i + j] = field::add(out[i + j], field::mul(a, b));
        }
    }
    trim(&out)
}

/// f(kX): reads the value `k` times further along, such as the next row.
pub fn shift(f: &[u64], k: u64) -> Poly {
    let shifted: Poly = f
        .iter()
        .enumerate()
        .map(|(i, &c)| field::mul(c, field::pow(k, i as u64)))
        .collect();
    trim(&shifted)
}

/// Long division: (quotient, remainder).
pub fn divide(f: &[u64], g: &[u64]) -> (Poly, Poly) {
    let (mut rest, g) = (trim(f), trim(g));
    let lead = field::inv(*g.last().expect("division by zero"));
    let mut quotient = vec![0; (rest.len() + 1).saturating_sub(g.len())];
    while rest.len() >= g.len() {
        let offset = rest.len() - g.len();
        let k = field::mul(rest[rest.len() - 1], lead);
        quotient[offset] = k;
        for (i, &c) in g.iter().enumerate() {
            rest[offset + i] = field::sub(rest[offset + i], field::mul(k, c));
        }
        rest = trim(&rest);
    }
    (trim(&quotient), rest)
}

/// The one polynomial of degree < xs.len() through the points (Lagrange).
pub fn interpolate(xs: &[u64], ys: &[u64]) -> Poly {
    let mut out = Poly::new();
    for (i, (&xi, &yi)) in xs.iter().zip(ys).enumerate() {
        let mut term = vec![yi];
        for (j, &xj) in xs.iter().enumerate() {
            if i != j {
                term = mul(&term, &[field::sub(0, xj), 1]);
                term = scale(&term, field::inv(field::sub(xi, xj)));
            }
        }
        out = add(&out, &term);
    }
    out
}
