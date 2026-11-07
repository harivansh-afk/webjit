//! Incremental Python frontend. Every chunk feeds the same Monty heap; host calls
//! suspend the VM while the asynchronous browser executor owns control.
use super::*;
use monty::{MontyRepl, ReplProgress};
use monty_types::{
    CallArgs, CompileOptions, ExcType, ExtFunctionResult, MontyException, MontyObject as Obj,
    NameLookupResult, PrintWriter, ResourceLimits, ResourceTracker,
};
use ruff_python_ast::{
    self as ast,
    visitor::{walk_expr, walk_stmt, Visitor},
};
use ruff_python_parser::parse_module;
use std::time::Duration;

const FUNCTIONS: &[&str] = &[
    "_write_guard",
    "_functions_call",
    "_functions_search",
    "find",
    "wait",
    "_sdk_fetch",
    "_sdk_start",
    "_sdk_result",
    "lift_html",
    "requests",
    "fetch",
    "js",
    "screenshot",
    "navigate",
    "click",
    "fill",
    "select",
    "key",
    "press",
    "parallel_read",
    "scroll",
    "expect_url",
    "expect_text",
    "expect",
    "exists",
    "state",
    "read",
    "read_all",
    "read_lines",
    "table",
    "read_re",
    "brief",
    "done",
    "require",
];
const LIMIT: Duration = webjit_cdp::budget::PROGRAM;
const MAX_SOURCE: usize = 1024 * 1024;

#[path = "python/chunks.rs"]
mod chunks;
#[path = "python/data_calls.rs"]
mod data_calls;
#[path = "python/derivation.rs"]
mod derivation;
#[path = "python/dispatch.rs"]
mod dispatch;
#[path = "python/dom_reads.rs"]
mod dom_reads;
#[path = "python/raw_data.rs"]
mod raw_data;
#[path = "python/runner.rs"]
mod runner;
#[path = "python/values.rs"]
pub(super) mod values;
#[path = "python/wait.rs"]
mod wait;
use chunks::{Imports, StatementChunks};
use values::*;
