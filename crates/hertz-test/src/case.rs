//! Test case descriptor.
use crate::TestResult;
pub trait TestCase {
    fn name(&self) -> &str;
    fn run(&self) -> TestResult;
}
pub struct TestFn {
    pub name: String,
    pub run_fn: Box<dyn Fn() -> TestResult + Send + Sync>,
}
impl TestCase for TestFn {
    fn name(&self) -> &str {
        &self.name
    }
    fn run(&self) -> TestResult {
        (self.run_fn)()
    }
}
