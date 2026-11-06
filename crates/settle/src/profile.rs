//! Where the milliseconds go. Spans nest by call order; `report` prints the tree.
//!
//! Deliberately not `tracing`: a 60-line collector that any command can print is worth more
//! than a subscriber stack, and the output is the product's first honest number.

use std::io::Write;
use std::sync::{Mutex, OnceLock};
use std::time::Instant;

struct Rec {
    name: &'static str,
    depth: usize,
    start_ms: f64,
    dur_ms: Option<f64>,
}

struct State {
    t0: Instant,
    depth: usize,
    recs: Vec<Rec>,
    enabled: bool,
}

fn state() -> &'static Mutex<State> {
    static S: OnceLock<Mutex<State>> = OnceLock::new();
    S.get_or_init(|| {
        Mutex::new(State {
            t0: Instant::now(),
            depth: 0,
            recs: vec![],
            enabled: std::env::var_os("WEBJIT_PROFILE_JSON").is_some(),
        })
    })
}

pub fn enable() {
    state().lock().unwrap().enabled = true;
}

pub struct Span {
    idx: Option<usize>,
    start: Instant,
}

pub fn span(name: &'static str) -> Span {
    let mut s = state().lock().unwrap();
    if !s.enabled {
        return Span {
            idx: None,
            start: Instant::now(),
        };
    }
    let start_ms = s.t0.elapsed().as_secs_f64() * 1000.0;
    let depth = s.depth;
    s.recs.push(Rec {
        name,
        depth,
        start_ms,
        dur_ms: None,
    });
    s.depth += 1;
    Span {
        idx: Some(s.recs.len() - 1),
        start: Instant::now(),
    }
}

impl Drop for Span {
    fn drop(&mut self) {
        if let Some(i) = self.idx {
            let mut s = state().lock().unwrap();
            let duration_ms = self.start.elapsed().as_secs_f64() * 1000.0;
            s.recs[i].dur_ms = Some(duration_ms);
            if let Some(path) = std::env::var_os("WEBJIT_PROFILE_JSON") {
                let r = &s.recs[i];
                let record = serde_json::json!({"pid":std::process::id(), "id":i,
                    "name":r.name,"depth":r.depth,"start_ms":r.start_ms,"duration_ms":duration_ms});
                if let Ok(mut file) = std::fs::OpenOptions::new()
                    .create(true)
                    .append(true)
                    .open(path)
                {
                    let _ = file.write_all(format!("{record}\n").as_bytes());
                }
            }
            s.depth = s.depth.saturating_sub(1);
        }
    }
}

pub fn report() -> String {
    let s = state().lock().unwrap();
    if !s.enabled {
        return String::new();
    }
    let mut out = vec![format!("{:>9}  {:>9}  span", "at ms", "dur ms")];
    for r in &s.recs {
        out.push(format!(
            "{:>9.1}  {:>9.1}  {}{}",
            r.start_ms,
            r.dur_ms.unwrap_or(0.0),
            "  ".repeat(r.depth),
            r.name
        ));
    }
    out.join("\n")
}

/// Machine-readable copies of completed spans for benchmark aggregation.
pub fn records() -> Vec<serde_json::Value> {
    state().lock().unwrap().recs.iter().filter_map(|r| r.dur_ms.map(|ms|
        serde_json::json!({"name": r.name, "depth": r.depth, "start_ms": r.start_ms, "duration_ms": ms})))
        .collect()
}
