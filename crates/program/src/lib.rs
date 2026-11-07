//! Sandboxed Python programs with guarded browser host functions.
mod executor;
mod glob;
mod grounding;
pub mod http_replay;
pub mod sdk;
pub mod sdk_fetch;
mod target;
mod write_kinds;
pub use executor::functions::{FunctionBody, FunctionLibrary, FunctionPlan};
pub use executor::{
    effect_report, Capture, DispatchPhase, Executor, FailureClass, Outcome, PreparationError,
    PrepareTarget, ReadTree, RefMemory, RevealTarget, RuntimeFailure, ScrollAction, Status,
    StepEffect, TransitionObserver, FETCH_DATA_LIMIT, FETCH_EXCERPT, HOST_EVIDENCE_LIMIT,
};
pub use target::{parse_target, ParseError};
pub use write_kinds::{write_kinds, WriteKind};

pub mod replay;

/// Fail closed for capabilities recorded before runtime effect classification.
pub use executor::write_contract::replay_eligible as runtime_replay_eligible;
