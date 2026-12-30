// toy7: the verifier, part 1
//
// Goal: recompute every die from the proof, then check the rules at z. The
// verifier never sees the trace.
// Book: Chapter 11, Verifying by hand.
//
//
//   Transcript::new(&statement(output))
//   say proof.t_root        alpha = draw(97)
//   say proof.c_root        z = outside()[draw(number of choices)]
//   say "(tz, tgz, cz)"     gamma = draw(97), then beta0 = draw(97)
//   say proof.f1_root       beta1 = draw(97)
//   say proof.final_value   N_QUERIES spots, each draw(8)

// `composition_at(z, tz, tgz, output, alpha)` is what C(z) must be.
use stark_kit::toy::{composition_at, outside, prove, statement, Dice, Proof, N_QUERIES};
use stark_kit::transcript::Transcript;

fn replay(output: u64, proof: &Proof) -> Dice {
    let mut tr = Transcript::new(&statement(output));
    tr.say(&proof.t_root);
    let alpha = tr.draw(97);
    tr.say(&proof.c_root);
    let choices = outside();
    let z = choices[tr.draw(choices.len() as u64) as usize];
    tr.say(&format!("({}, {}, {})", proof.tz, proof.tgz, proof.cz));
    let gamma = tr.draw(97);
    let beta0 = tr.draw(97);
    tr.say(&proof.f1_root);
    let beta1 = tr.draw(97);
    tr.say(&proof.final_value.to_string());
    let spots = (0..N_QUERIES).map(|_| tr.draw(8) as usize).collect();
    Dice {
        alpha,
        z,
        gamma,
        beta0,
        beta1,
        spots,
    }
}

/// Do the answers at z obey the rules?
fn check_surprise(output: u64, proof: &Proof, dice: &Dice) -> bool {
    proof.cz == composition_at(dice.z, proof.tz, proof.tgz, output, dice.alpha)
}

// Don't change the tests
#[test]
fn the_dice_from_the_book() {
    let (output, proof) = prove(3);
    let expected = Dice {
        alpha: 12,
        z: 9,
        gamma: 2,
        beta0: 14,
        beta1: 8,
        spots: vec![3, 1],
    };
    assert_eq!(replay(output, &proof), expected);
}

#[test]
fn honest_answers_pass() {
    let (output, proof) = prove(3);
    assert!(check_surprise(output, &proof, &replay(output, &proof)));
}

#[test]
fn a_false_output_or_answer_fails() {
    let (output, mut proof) = prove(3);
    assert!(!check_surprise(18, &proof, &replay(18, &proof)));
    proof.cz = (proof.cz + 1) % 97;
    assert!(!check_surprise(output, &proof, &replay(output, &proof)));
}
