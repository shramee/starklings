//! Fiat-Shamir: the verifier's dice are a hash of everything said so far (Chapters 8, 10).

use crate::merkle::h;

pub struct Transcript {
    pub state: String,
}

impl Transcript {
    /// `statement` is the public claim as text, such as `('tiny-stark 856', 17)`.
    pub fn new(statement: &str) -> Self {
        Transcript {
            state: h(&["start", statement]),
        }
    }

    /// The prover speaks.
    pub fn say(&mut self, message: &str) {
        self.state = h(&[&self.state, message]);
    }

    /// A die with `n` faces, 0 to n - 1: the state, read as one big number, modulo n.
    pub fn draw(&mut self, n: u64) -> u64 {
        self.state = h(&[&self.state, "draw"]);
        (0..32).fold(0, |rest, i| {
            let byte = u64::from_str_radix(&self.state[2 * i..2 * i + 2], 16).unwrap();
            (256 * rest + byte) % n
        })
    }
}
