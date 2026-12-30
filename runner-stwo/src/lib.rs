//! Ready code for the Stwo exercises, following Chapters 15 to 18 of "STARKs by Hand".
//!
//! The claim: "I know a start that gives `output` after three steps of
//! x -> x^2 + 1" in M31. Stwo has no zero-knowledge: a proof does not hide the
//! secret.

use num_traits::{One, Zero};
use stwo::core::air::Component;
use stwo::core::channel::{Blake2sM31Channel, Channel};
use stwo::core::fields::m31::BaseField;
use stwo::core::fields::qm31::SecureField;
use stwo::core::fields::FieldExpOps;
use stwo::core::fri::FriConfig;
use stwo::core::pcs::{CommitmentSchemeVerifier, PcsConfig};
use stwo::core::poly::circle::CanonicCoset;
use stwo::core::proof::StarkProof;
use stwo::core::utils::bit_reverse_coset_to_circle_domain_order;
use stwo::core::vcs_lifted::blake2_merkle::{Blake2sM31MerkleChannel, Blake2sM31MerkleHasher};
use stwo::core::verifier::verify as stwo_verify;
use stwo::prover::backend::simd::column::BaseColumn;
use stwo::prover::backend::simd::SimdBackend;
use stwo::prover::poly::circle::{CircleEvaluation, PolyOps};
use stwo::prover::poly::BitReversedOrder;
use stwo::prover::{prove, CommitmentSchemeProver};
use stwo_constraint_framework::preprocessed_columns::PreProcessedColumnId;
use stwo_constraint_framework::{
    EvalAtRow, FrameworkComponent, FrameworkEval, TraceLocationAllocator, ORIGINAL_TRACE_IDX,
};

/// 16 rows: the smallest the book runs on the SIMD backend.
pub const LOG_ROWS: u32 = 4;

pub type Proof = StarkProof<Blake2sM31MerkleHasher>;
/// A column in Stwo's storage order.
pub type Column = CircleEvaluation<SimdBackend, BaseField, BitReversedOrder>;
pub type Root =
    <Blake2sM31MerkleHasher as stwo::core::vcs_lifted::merkle_hasher::MerkleHasherLifted>::Hash;

// ---- the trace ----

/// `rows` rows of x -> x^2 + 1, the secret first.
pub fn run(secret: u32, rows: usize) -> Vec<BaseField> {
    let mut x = BaseField::from(secret);
    (0..rows)
        .map(|_| {
            let row = x;
            x = x.square() + BaseField::one();
            row
        })
        .collect()
}

/// The 3-step run, rows 0 to 3, laid down four times.
pub fn run_three_steps(secret: u32) -> Vec<BaseField> {
    run(secret, 4).repeat(4)
}

/// 1 on the last row of each copy: 0, 0, 0, 1, four times.
pub fn is_last_rows() -> Vec<BaseField> {
    [0u32, 0, 0, 1].map(BaseField::from).repeat(4)
}

/// Rows in time order in, a column in Stwo's order out.
pub fn to_column(mut rows: Vec<BaseField>) -> Column {
    bit_reverse_coset_to_circle_domain_order(&mut rows);
    let domain = CanonicCoset::new(LOG_ROWS).circle_domain();
    CircleEvaluation::new(domain, BaseColumn::from_iter(rows))
}

// ---- the rules ----

pub fn is_last_id() -> PreProcessedColumnId {
    PreProcessedColumnId {
        id: "is_last".into(),
    }
}

#[derive(Clone)]
pub struct SquarePlusOne {
    /// Public: the value each last row must hold.
    pub output: BaseField,
}

impl FrameworkEval for SquarePlusOne {
    fn log_size(&self) -> u32 {
        LOG_ROWS
    }

    fn max_constraint_log_degree_bound(&self) -> u32 {
        LOG_ROWS + 1
    }

    fn evaluate<E: EvalAtRow>(&self, mut eval: E) -> E {
        let one = E::F::from(BaseField::one());
        let is_last = eval.get_preprocessed_column(is_last_id());
        let [now, next] = eval.next_interaction_mask(ORIGINAL_TRACE_IDX, [0, 1]);

        // Every row but the last: next = now^2 + 1
        eval.add_constraint((one.clone() - is_last.clone()) * (next - now.square() - one));
        // Last row only: now = output
        eval.add_constraint(is_last * (now - E::F::from(self.output)));
        eval
    }
}

pub fn component<R: FrameworkEval>(rules: R) -> FrameworkComponent<R> {
    let mut alloc = TraceLocationAllocator::new_with_preprocessed_columns(&[is_last_id()]);
    FrameworkComponent::new(&mut alloc, rules, SecureField::zero())
}

// ---- settings and transcript ----

/// Bits of security by the proven (Johnson) bound, as Chapter 18 counts them:
/// each query is worth about half its blowup bits.
pub fn proven_bits(pow_bits: u32, log_blowup: u32, n_queries: u32) -> u32 {
    pow_bits + log_blowup * n_queries / 2
}

/// 20 proof-of-work bits, blowup 2^2 and 80 queries: 100 bits by the proven bound.
pub fn config() -> PcsConfig {
    PcsConfig {
        pow_bits: 20,
        // last layer degree 2^0, blowup 2^2, 80 queries, fold by 2 each time
        fri_config: FriConfig::new(0, 2, 80, 1),
        lifting_log_size: None,
    }
}

/// The settings and the public output go in before anything else.
pub fn start_transcript(config: PcsConfig, output: BaseField) -> Blake2sM31Channel {
    let mut channel = Blake2sM31Channel::default();
    config.mix_into(&mut channel);
    channel.mix_u32s(&[LOG_ROWS, output.0]);
    channel
}

// ---- prover ----

fn twiddles(log_size: u32) -> stwo::prover::poly::twiddles::TwiddleTree<SimdBackend> {
    SimdBackend::precompute_twiddles(CanonicCoset::new(log_size).circle_domain().half_coset)
}

/// Proves two columns under the given settings and rules. None if a rule is broken.
pub fn prove_columns<R: FrameworkEval + Sync>(
    config: PcsConfig,
    rules: R,
    is_last: Column,
    trace: Column,
    output: BaseField,
) -> Option<Proof> {
    let twiddles = twiddles(LOG_ROWS + 1 + config.fri_config.log_blowup_factor);
    let channel = &mut start_transcript(config, output);
    let mut scheme =
        CommitmentSchemeProver::<SimdBackend, Blake2sM31MerkleChannel>::new(config, &twiddles);

    // Tree 0: preprocessed columns. Tree 1: the trace.
    for column in [is_last, trace] {
        let mut tree = scheme.tree_builder();
        tree.extend_evals(vec![column]);
        tree.commit(channel);
    }

    prove(&[&component(rules)], channel, scheme).ok()
}

pub fn prove_rows(
    is_last: Vec<BaseField>,
    rows: Vec<BaseField>,
    output: BaseField,
) -> Option<Proof> {
    prove_columns(
        config(),
        SquarePlusOne { output },
        to_column(is_last),
        to_column(rows),
        output,
    )
}

pub fn prove_secret(secret: u32) -> (BaseField, Proof) {
    let rows = run_three_steps(secret);
    let output = rows[3];
    let proof = prove_rows(is_last_rows(), rows, output).expect("honest trace");
    (output, proof)
}

// ---- verifier ----

/// The Merkle root of the agreed `is_last` column, computed by the verifier itself.
pub fn trusted_preprocessed_root() -> Root {
    let twiddles = twiddles(LOG_ROWS + config().fri_config.log_blowup_factor);
    let mut scheme =
        CommitmentSchemeProver::<SimdBackend, Blake2sM31MerkleChannel>::new(config(), &twiddles);
    let mut tree = scheme.tree_builder();
    tree.extend_evals(vec![to_column(is_last_rows())]);
    tree.commit(&mut Blake2sM31Channel::default());
    scheme.roots()[0]
}

/// Checks everything except where the preprocessed column came from. Unsafe alone!
pub fn verify_any_selector<R: FrameworkEval>(
    rules: R,
    output: BaseField,
    proof: Proof,
) -> Result<(), String> {
    let component = component(rules);
    // The verifier's own settings, never `proof.config`.
    let channel = &mut start_transcript(config(), output);
    let mut scheme = CommitmentSchemeVerifier::<Blake2sM31MerkleChannel>::new(config());

    let sizes = component.trace_log_degree_bounds();
    scheme.commit(proof.commitments[0], &sizes[0], channel);
    scheme.commit(proof.commitments[1], &sizes[1], channel);
    stwo_verify(&[&component], channel, &mut scheme, proof).map_err(|e| e.to_string())
}

/// `is_last` is part of the statement: it comes from the verifier, never from the proof.
pub fn verify_with<R: FrameworkEval>(
    rules: R,
    output: BaseField,
    proof: Proof,
) -> Result<(), String> {
    if proof.commitments[0] != trusted_preprocessed_root() {
        return Err("preprocessed columns are not the agreed ones".into());
    }
    verify_any_selector(rules, output, proof)
}

pub fn verify_proof(output: BaseField, proof: Proof) -> Result<(), String> {
    verify_with(SquarePlusOne { output }, output, proof)
}
