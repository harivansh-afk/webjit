//! The line-oriented browser program language and its asynchronous executor.
mod executor;
mod glob;
mod parser;
pub use executor::StatementChunks;
pub use executor::{parallel_groups, Capture, Executor, Outcome, Status, StepEffect};
pub use parser::{parse, parse_target, unparse, ParseError};

pub mod sdk;
