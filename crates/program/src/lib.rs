//! The line-oriented browser program language and its asynchronous executor.
mod executor;
mod parser;
pub use executor::{parallel_groups, Executor, Outcome, Status};
pub use parser::{parse, ParseError};
