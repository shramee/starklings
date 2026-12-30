// toy7: the verifier, part 1
//
// Goal: recompute every die from the proof, then check the rules at z. The
// verifier never sees the trace.
// Book: Chapter 11, Verifying by hand.
//
// Fill in `replay` and `check_surprise`. The order of the conversation:
//
//   Transcript::new(&statement(output))
//   say proof.t_root        alpha = draw(97)
//   say proof.c_root        z = outside()[draw(number of choices)]
//   say "(tz, tgz, cz)"     gamma = draw(97), then beta0 = draw(97)
//   say proof.f1_root       beta1 = draw(97)
//   say proof.final_value   N_QUERIES spots, each draw(8)

// I AM NOT DONE

// `composition_at(z, tz, tgz, output, alpha)` is what C(z) must be.
use stark_kit::toy::{composition_at, outside, prove, statement, Dice, Proof, N_QUERIES};
use stark_kit::transcript::Transcript;

fn replay(output: u64, proof: &Proof) -> Dice {
    todo!()
}

/// Do the answers at z obey the rules?
fn check_surprise(output: u64, proof: &Proof, dice: &Dice) -> bool {
    todo!()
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
