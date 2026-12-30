// stwo4: bind the statement
//
// Goal: put the settings and the public output into the transcript before
// anything else. Stwo cannot know what your statement is.
// Book: Chapter 8 and "Proving and verifying" in Chapter 17.
//
//
//     config.mix_into(&mut channel)
//     channel.mix_u32s(&[LOG_ROWS, output.0])

use stwo::core::channel::{Blake2sM31Channel, Channel};
use stwo::core::fields::m31::BaseField;
use stwo::core::fri::FriConfig;
use stwo::core::pcs::PcsConfig;
use stwo_kit::{config, LOG_ROWS};

fn start_transcript(config: PcsConfig, output: BaseField) -> Blake2sM31Channel {
    // Start from Blake2sM31Channel::default() and return the channel.
    let mut channel = Blake2sM31Channel::default();
    config.mix_into(&mut channel);
    channel.mix_u32s(&[LOG_ROWS, output.0]);
    channel
}

// Don't change the tests
fn state(config: PcsConfig, output: u32) -> Vec<u8> {
    let channel = start_transcript(config, BaseField::from(output));
    channel.digest().0.to_vec()
}

#[test]
fn the_output_is_bound() {
    assert_ne!(state(config(), 10202), state(config(), 10203));
}

#[test]
fn the_settings_are_bound() {
    let weak = PcsConfig {
        fri_config: FriConfig::new(0, 2, 1, 1),
        ..config()
    };
    assert_ne!(state(config(), 10202), state(weak, 10202));
}

#[test]
fn prover_and_verifier_start_alike() {
    let ready = stwo_kit::start_transcript(config(), BaseField::from(10202));
    assert_eq!(state(config(), 10202), ready.digest().0.to_vec());
}
