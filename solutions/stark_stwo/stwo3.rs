// stwo3: choose the settings
//
// Goal: count security by the bound that is proven, and pick settings that
// reach 100 bits.
// Book: "Taking the settings from the prover" in Chapter 18.
//
//     proven bits = pow_bits + log_blowup * n_queries / 2
//
// (Each query is worth about half its blowup bits. Stwo's `security_bits()`
// uses the whole of them, which is an estimate with no proof behind it.)

use stwo::core::fields::m31::BaseField;
use stwo::core::fri::FriConfig;
use stwo::core::pcs::PcsConfig;
use stwo_kit::{is_last_rows, prove_columns, run_three_steps, to_column, SquarePlusOne};

fn proven_bits(pow_bits: u32, log_blowup: u32, n_queries: u32) -> u32 {
    pow_bits + log_blowup * n_queries / 2
}

/// At least 100 proven bits. Keep pow_bits at most 24, or proving gets slow.
fn config() -> PcsConfig {
    // FriConfig::new(0, log_blowup, n_queries, 1). The book keeps 20
    // proof-of-work bits and a log blowup of 2. How many queries does it take?
    PcsConfig {
        pow_bits: 20,
        fri_config: FriConfig::new(0, 2, 80, 1),
        lifting_log_size: None,
    }
}

// Don't change the tests
#[test]
fn the_count_from_chapter_18() {
    assert_eq!(proven_bits(20, 2, 50), 70);
    assert_eq!(proven_bits(0, 4, 10), 20);
}

#[test]
fn your_settings_reach_100_bits() {
    let c = config();
    let fri = c.fri_config;
    let bits = proven_bits(c.pow_bits, fri.log_blowup_factor, fri.n_queries as u32);
    assert!(bits >= 100, "only {bits} proven bits");
    assert!(c.pow_bits <= 24, "a smaller proof of work, more queries");
}

#[test]
fn stwo_proves_under_your_settings() {
    let output = BaseField::from(10202);
    let rules = SquarePlusOne { output };
    let trace = to_column(run_three_steps(3));
    let proof = prove_columns(config(), rules, to_column(is_last_rows()), trace, output);
    assert!(proof.is_some());
}
