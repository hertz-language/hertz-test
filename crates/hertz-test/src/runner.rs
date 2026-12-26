//! Sequential runner foundation.
use crate::{TestCase, TestOutcome, TestResult};
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct RunnerSummary {
    pub passed: usize,
    pub failed: usize,
    pub ignored: usize,
    pub infrastructure_errors: usize,
}
#[derive(Default)]
pub struct Runner;
impl Runner {
    #[must_use]
    pub const fn new() -> Self {
        Self
    }
    pub fn run(&self, cases: &[&dyn TestCase]) -> (Vec<TestResult>, RunnerSummary) {
        let mut results = Vec::with_capacity(cases.len());
        let mut s = RunnerSummary::default();
        for case in cases {
            let result = case.run();
            match &result.outcome {
                TestOutcome::Passed => s.passed += 1,
                TestOutcome::Failed(_) => s.failed += 1,
                TestOutcome::Ignored(_) => s.ignored += 1,
                TestOutcome::InfrastructureError(_) => s.infrastructure_errors += 1,
            }
            results.push(result);
        }
        (results, s)
    }
}
