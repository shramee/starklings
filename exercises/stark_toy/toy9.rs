// toy9: a proof with no queries
//
// Goal: play the cheater. A verifier that checks "whatever openings the proof
// holds" accepts a proof that holds none. Forge one for the false claim
// "the output is 18": no secret leads to 18.
// Book: "Verifying by hand" (Chapter 11) and Chapter 12, Trying to cheat.
//
// Fill in `forge`. With no openings, nothing ties the roots or the final value
// to any table, so they can be any text and number. Only the check at z is
// left: pick tz and tgz freely, replay the dice as the verifier will, and
// compute the cz that passes.
//
//   Transcript::new(&statement(18))
//   say t_root      alpha = draw(97)
//   say c_root      z = outside()[draw(number of choices)]

// I AM NOT DONE

use stark_kit::toy::{
    composition_at, outside, statement, verify, verify_without_count_check, Proof, Reject,
};
use stark_kit::transcript::Transcript;

/// A proof that the careless verifier accepts for the output 18.
fn forge() -> Proof {
    todo!()
}

// Don't change the tests
#[test]
fn the_careless_verifier_is_fooled() {
    assert_eq!(verify_without_count_check(18, &forge()), Ok(()));
}

#[test]
fn the_strict_verifier_is_not() {
    assert_eq!(verify(18, &forge()), Err(Reject::QueryCount));
}
