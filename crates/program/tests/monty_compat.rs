use monty::{MontyRepl, ReplProgress};
use monty_types::{CompileOptions, PrintWriter, ResourceLimits, ResourceTracker};

#[test]
fn generated_sdk_compatibility() {
    let run = |code: &str| {
        MontyRepl::new(
            "probe.py",
            ResourceTracker::new(ResourceLimits::default()),
            CompileOptions::default(),
        )
        .feed_start(code, vec![], PrintWriter::Disabled)
    };
    assert!(matches!(run("from dataclasses import dataclass\n@dataclass\nclass Row:\n    value: 'str | None' = None\nr = Row(value='ok')\nr.value"), Ok(ReplProgress::Complete { .. })));
    assert!(run("class Deopt(ValueError):\n    pass").is_err());
    assert!(matches!(run("class Site:\n    def search(self, q: str):\n        return [{'value': q}]\nsite = Site()\nsite.search('ok')"), Ok(ReplProgress::Complete { .. })));
}
