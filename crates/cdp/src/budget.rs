//! Deadlines are resource budgets, never evidence that a page is ready.
#[cfg(not(test))]
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

#[cfg(not(test))]
static LATENCY_US: AtomicU64 = AtomicU64::new(0);

#[cfg(test)]
thread_local! { static TEST_LATENCY_US: std::cell::Cell<u64> = const { std::cell::Cell::new(0) }; }

fn latency_us() -> u64 {
    #[cfg(test)]
    {
        TEST_LATENCY_US.get()
    }
    #[cfg(not(test))]
    {
        LATENCY_US.load(Ordering::Relaxed)
    }
}

/// Adaptive budgets allow for load, but may never extend these walls.
pub const HOST_CALL: Duration = Duration::from_secs(15);
pub const PROGRAM: Duration = Duration::from_secs(60);

/// Retain a decaying high-water mark: a busy renderer gets time to recover.
pub(crate) fn observe(elapsed: Duration) {
    let sample = elapsed.as_micros().min(u64::MAX as u128) as u64;
    #[cfg(test)]
    TEST_LATENCY_US.set(sample.max(TEST_LATENCY_US.get().saturating_mul(7) / 8));
    #[cfg(not(test))]
    let _ = LATENCY_US.try_update(Ordering::Relaxed, Ordering::Relaxed, |old| {
        Some(sample.max(old.saturating_mul(7) / 8))
    });
}

pub fn scale() -> f64 {
    let cores = std::thread::available_parallelism().map_or(1., |n| n.get() as f64);
    let runnable = std::fs::read_to_string("/proc/loadavg")
        .ok()
        .and_then(|s| {
            let fields: Vec<_> = s.split_whitespace().collect();
            let average = fields.first()?.parse::<f64>().ok()?;
            let running = fields.get(3)?.split('/').next()?.parse::<f64>().ok()?;
            Some(average.max(running))
        })
        .unwrap_or(0.);
    // Twenty milliseconds is the reference CDP round trip, not a delay. Both
    // host contention and observed renderer/transport latency extend deadlines.
    (1. + runnable / cores)
        .max(latency_us() as f64 / 20_000.)
        .clamp(1., 64.)
}

pub fn scaled(base: Duration) -> Duration {
    base.mul_f64(scale()).min(HOST_CALL)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn activity_never_removes_the_absolute_ceiling() {
        assert!(scaled(Duration::from_secs(5)) <= HOST_CALL);
        assert!(scaled(Duration::from_secs(600)) <= HOST_CALL);
    }
}
