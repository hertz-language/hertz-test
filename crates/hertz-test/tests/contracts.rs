use hertz_test::{Runner, TestFn, TestOutcome, TestResult};
#[test]
fn runner_counts_outcomes() {
    let p = TestFn {
        name: "pass".into(),
        run_fn: Box::new(|| TestResult::passed("pass")),
    };
    let f = TestFn {
        name: "fail".into(),
        run_fn: Box::new(|| TestResult {
            name: "fail".into(),
            outcome: TestOutcome::Failed("expected".into()),
        }),
    };
    let (_, s) = Runner::new().run(&[&p, &f]);
    assert_eq!(s.passed, 1);
    assert_eq!(s.failed, 1);
}
