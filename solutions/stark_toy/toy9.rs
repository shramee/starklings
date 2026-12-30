// toy9: a proof with no queries
//
// Goal: play the cheater. A verifier that checks "whatever openings the proof
// holds" accepts a proof that holds none. Forge one for the false claim
// "the output is 18": no secret leads to 18.
// Book: "Verifying by hand" (Chapter 11) and Chapter 12, Trying to cheat.
//
//
//   Transcript::new(&statement(18))
//   say t_root      alpha = draw(97)
//   say c_root      z = outside()[draw(number of choices)]

use stark_kit::toy::{
    composition_at, outside, statement, verify, verify_without_count_check, Proof, Reject,
};
use stark_kit::transcript::Transcript;

/// A proof that the careless verifier accepts for the output 18.
fn forge() -> Proof {
    let (t_root, c_root) = (String::from("no trace"), String::from("no table"));
    let mut tr = Transcript::new(&statement(18));
    tr.say(&t_root);
    let alpha = tr.draw(97);
    tr.say(&c_root);
    let choices = outside();
    let z = choices[tr.draw(choices.len() as u64) as usize];
    Proof {
        t_root,
        c_root,
        tz: 0,
        tgz: 0,
        cz: composition_at(z, 0, 0, 18, alpha),
        f1_root: String::new(),
        final_value: 0,
        queries: Vec::new(),
    }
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
