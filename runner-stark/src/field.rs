//! Arithmetic modulo 97. Every value is kept in 0..P.

pub const P: u64 = 97;

pub fn add(a: u64, b: u64) -> u64 {
    (a + b) % P
}

pub fn sub(a: u64, b: u64) -> u64 {
    (a + P - b % P) % P
}

pub fn mul(a: u64, b: u64) -> u64 {
    a * b % P
}

pub fn pow(mut base: u64, mut exp: u64) -> u64 {
    let mut result = 1;
    while exp > 0 {
        if exp % 2 == 1 {
            result = mul(result, base);
        }
        base = mul(base, base);
        exp /= 2;
    }
    result
}

/// 1/a, by Fermat: a^(P-2) * a = 1.
pub fn inv(a: u64) -> u64 {
    assert!(a % P != 0, "no inverse of 0");
    pow(a, P - 2)
}
