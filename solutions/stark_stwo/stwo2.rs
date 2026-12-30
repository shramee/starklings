// stwo2: the rules, written once
//
// Goal: write the two rules as constraints. The prover runs `evaluate` on the
// whole trace and the verifier runs it at one surprise point.
// Book: Chapter 16, Writing the rules in Rust.
//
// In Stwo every constraint applies to every row, so the column `is_last`
// switches the rules:
//
//     (1 - is_last) * (next - now^2 - 1) = 0
//     is_last * (now - output) = 0
//
//
//     eval.get_preprocessed_column(is_last_id())           the selector
//     eval.next_interaction_mask(ORIGINAL_TRACE_IDX, [0, 1])   [now, next]
//     eval.add_constraint(..)                              must be zero
//
// E::F::from(x) turns a BaseField value into the type the columns have.
// Return `eval` at the end.

use num_traits::One;
use stwo::core::fields::m31::BaseField;
use stwo::core::fields::FieldExpOps;
use stwo_constraint_framework::{EvalAtRow, FrameworkEval, ORIGINAL_TRACE_IDX};
use stwo_kit::{
    config, is_last_id, is_last_rows, prove_columns, run_three_steps, to_column, verify_with,
    Proof, LOG_ROWS,
};

#[derive(Clone)]
struct Rules {
    output: BaseField,
}

impl FrameworkEval for Rules {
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
        eval.add_constraint((one.clone() - is_last.clone()) * (next - now.square() - one));
        eval.add_constraint(is_last * (now - E::F::from(self.output)));
        eval
    }
}

// Don't change the tests
fn prove(rows: Vec<BaseField>, output: BaseField) -> Option<Proof> {
    let is_last = to_column(is_last_rows());
    prove_columns(config(), Rules { output }, is_last, to_column(rows), output)
}

#[test]
fn an_honest_trace_is_proved() {
    let output = BaseField::from(10202);
    let proof = prove(run_three_steps(3), output).expect("honest trace");
    assert_eq!(verify_with(Rules { output }, output, proof), Ok(()));
}

#[test]
fn a_broken_step_cannot_be_proved() {
    let mut rows = run_three_steps(3);
    rows[5] += BaseField::one();
    assert!(prove(rows, BaseField::from(10202)).is_none());
}

#[test]
fn a_wrong_output_cannot_be_proved() {
    assert!(prove(run_three_steps(3), BaseField::from(10203)).is_none());
}
