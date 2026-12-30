// transcript1: dice without a dealer
//
// Goal: replace the verifier's dice with a hash of everything said so far.
// Book: Chapter 8, and "The bytes that get hashed" in Chapter 10.

// `h(&[a, b])` is the SHA-256 of "a|b", as 64 hex characters.
use stark_kit::merkle::h;

struct Transcript {
    state: String,
}

impl Transcript {
    fn new(statement: &str) -> Self {
        Transcript {
            state: h(&["start", statement]),
        }
    }

    /// The new state is the hash of the state and the message.
    fn say(&mut self, message: &str) {
        self.state = h(&[&self.state, message]);
    }

    /// A die with `n` faces. The new state is the hash of the state and "draw".
    /// The result is that state, read as one 256-bit number, modulo `n`.
    fn draw(&mut self, n: u64) -> u64 {
        // Take the remainder one byte at a time: start with r = 0 and, for
        // each of the 32 bytes (two hex characters each), r = (256 r + byte) % n.
        // `u64::from_str_radix(text, 16)` reads hex.
        self.state = h(&[&self.state, "draw"]);
        (0..32).fold(0, |r, i| {
            let byte = u64::from_str_radix(&self.state[2 * i..2 * i + 2], 16).unwrap();
            (256 * r + byte) % n
        })
    }
}

// Don't change the tests
#[test]
fn the_dice_from_the_book() {
    let mut tr = Transcript::new("('tiny-stark 856', 17)");
    assert!(tr.state.starts_with("b54c5d2e"));
    tr.say("8b4ccb64e18adaef7f544258830f2ad541167d41a4c4a89259e07bc3b42ff843");
    assert!(tr.state.starts_with("ac43468f"));
    assert_eq!(tr.draw(97), 12, "alpha");
    tr.say("36bb71abf0e0a0777675ac6f53b85360ad11d3fcac39f31f829bf01fa3b7475a");
    assert_eq!(tr.draw(76), 5, "the index that picks z");
}

#[test]
fn changing_the_statement_changes_every_die() {
    let mut a = Transcript::new("('tiny-stark 856', 17)");
    let mut b = Transcript::new("('tiny-stark 856', 18)");
    let dice = |t: &mut Transcript| [t.draw(97), t.draw(97), t.draw(97), t.draw(97)];
    assert_ne!(dice(&mut a), dice(&mut b));
}
