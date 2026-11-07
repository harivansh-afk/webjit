//! Bounded timing spans. JSON diagnostics are private and rotate at 1 MiB.
use std::collections::{HashMap, VecDeque};
use std::io::Write;
use std::path::Path;
use std::sync::{Mutex, OnceLock};
use std::time::Instant;

const MAX_RECORDS: usize = 4096;
const MAX_LOG_BYTES: u64 = 1024 * 1024;
#[derive(Clone, Copy, Hash, PartialEq, Eq)]
enum Owner {
    Task(tokio::task::Id),
    Thread(std::thread::ThreadId),
}
struct Rec {
    id: u64,
    name: &'static str,
    depth: usize,
    start_ms: f64,
    dur_ms: Option<f64>,
}
struct State {
    t0: Instant,
    depths: HashMap<Owner, usize>,
    recs: VecDeque<Rec>,
    next: u64,
    dropped: u64,
    enabled: bool,
}
impl State {
    fn new(enabled: bool) -> Self {
        Self {
            t0: Instant::now(),
            depths: HashMap::new(),
            recs: VecDeque::new(),
            next: 0,
            dropped: 0,
            enabled,
        }
    }
    fn begin(&mut self, name: &'static str, owner: Owner) -> Option<u64> {
        if !self.enabled {
            return None;
        }
        if self.depths.len() >= MAX_RECORDS && !self.depths.contains_key(&owner) {
            self.dropped += 1;
            return None;
        }
        let depth = *self.depths.entry(owner).or_default();
        self.depths.insert(owner, depth.saturating_add(1));
        if self.recs.len() == MAX_RECORDS {
            self.recs.pop_front();
            self.dropped += 1;
        }
        let id = self.next;
        self.next = self.next.wrapping_add(1);
        self.recs.push_back(Rec {
            id,
            name,
            depth,
            start_ms: self.t0.elapsed().as_secs_f64() * 1000.,
            dur_ms: None,
        });
        Some(id)
    }
    fn finish(&mut self, id: u64, owner: Owner, duration_ms: f64) -> Option<serde_json::Value> {
        if let Some(depth) = self.depths.get_mut(&owner) {
            *depth = depth.saturating_sub(1);
            if *depth == 0 {
                self.depths.remove(&owner);
            }
        }
        let r = self.recs.iter_mut().find(|r| r.id == id)?;
        r.dur_ms = Some(duration_ms);
        Some(
            serde_json::json!({"pid":std::process::id(),"id":id,"name":r.name,"depth":r.depth,"start_ms":r.start_ms,"duration_ms":duration_ms}),
        )
    }
}
fn state() -> &'static Mutex<State> {
    static S: OnceLock<Mutex<State>> = OnceLock::new();
    S.get_or_init(|| {
        Mutex::new(State::new(
            std::env::var_os("WEBJIT_PROFILE_JSON").is_some(),
        ))
    })
}
pub fn enable() {
    state().lock().unwrap().enabled = true;
}
pub struct Span {
    id: Option<u64>,
    owner: Owner,
    start: Instant,
}
pub fn span(name: &'static str) -> Span {
    let owner = tokio::task::try_id()
        .map(Owner::Task)
        .unwrap_or_else(|| Owner::Thread(std::thread::current().id()));
    let id = state().lock().unwrap().begin(name, owner);
    Span {
        id,
        owner,
        start: Instant::now(),
    }
}
impl Drop for Span {
    fn drop(&mut self) {
        let Some(id) = self.id else {
            return;
        };
        let record = state().lock().unwrap().finish(
            id,
            self.owner,
            self.start.elapsed().as_secs_f64() * 1000.,
        );
        if let (Some(record), Some(path)) = (record, std::env::var_os("WEBJIT_PROFILE_JSON")) {
            if let Err(error) = append(Path::new(&path), &record) {
                // Do not flood long-lived MCP stderr after a persistent IO failure.
                static WARNED: std::sync::atomic::AtomicBool =
                    std::sync::atomic::AtomicBool::new(false);
                if !WARNED.swap(true, std::sync::atomic::Ordering::Relaxed) {
                    eprintln!("webjit profile: {error}; check WEBJIT_PROFILE_JSON directory permissions/free space");
                }
            }
        }
    }
}
fn append(path: &Path, record: &serde_json::Value) -> std::io::Result<()> {
    use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
    // Stable lock path, including across rotation and independent MCP processes.
    let lock_path = path.with_file_name(format!(
        "{}.lock",
        path.file_name().unwrap_or_default().to_string_lossy()
    ));
    let lock = std::fs::OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .mode(0o600)
        .open(lock_path)?;
    lock.try_lock()?;
    let mut file = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .mode(0o600)
        .open(path)?;
    file.set_permissions(std::fs::Permissions::from_mode(0o600))?;
    let line = format!("{record}\n");
    if file.metadata()?.len().saturating_add(line.len() as u64) > MAX_LOG_BYTES {
        let previous = path.with_file_name(format!(
            "{}.1",
            path.file_name().unwrap_or_default().to_string_lossy()
        ));
        // Repair legacy oversized logs too, preserving complete tail records.
        if file.metadata()?.len() > MAX_LOG_BYTES {
            use std::io::{Read, Seek, SeekFrom};
            let mut input = std::fs::File::open(path)?;
            input.seek(SeekFrom::End(-(MAX_LOG_BYTES as i64)))?;
            let mut tail = Vec::with_capacity(MAX_LOG_BYTES as usize);
            input.take(MAX_LOG_BYTES).read_to_end(&mut tail)?;
            let start = tail
                .iter()
                .position(|b| *b == b'\n')
                .map_or(tail.len(), |i| i + 1);
            file.set_len(0)?;
            file.write_all(&tail[start..])?;
        }
        std::fs::rename(path, previous)?;
        file = std::fs::OpenOptions::new()
            .create_new(true)
            .write(true)
            .mode(0o600)
            .open(path)?;
    }
    file.write_all(line.as_bytes())
}
pub fn report() -> String {
    let s = state().lock().unwrap();
    if !s.enabled {
        return String::new();
    }
    let mut out = vec![format!("{:>9}  {:>9}  span", "at ms", "dur ms")];
    if s.dropped > 0 {
        out.push(format!("{} older spans omitted (4096 retained)", s.dropped));
    }
    for r in &s.recs {
        out.push(format!(
            "{:>9.1}  {:>9.1}  {}{}",
            r.start_ms,
            r.dur_ms.unwrap_or(0.),
            "  ".repeat(r.depth.min(32)),
            r.name
        ));
    }
    out.join("\n")
}
pub fn records() -> Vec<serde_json::Value> {
    state()
        .lock()
        .unwrap()
        .recs
        .iter()
        .filter_map(|r| {
            r.dur_ms.map(|ms|
        serde_json::json!({"name":r.name,"depth":r.depth,"start_ms":r.start_ms,"duration_ms":ms}))
        })
        .collect()
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn evicted_active_span_can_finish_and_depth_is_released() {
        let owner = Owner::Thread(std::thread::current().id());
        let mut s = State::new(true);
        let outer = s.begin("outer", owner).unwrap();
        for _ in 0..MAX_RECORDS * 2 {
            let id = s.begin("inner", owner).unwrap();
            s.finish(id, owner, 1.);
        }
        assert_eq!(s.recs.len(), MAX_RECORDS);
        assert!(s.finish(outer, owner, 2.).is_none());
        assert!(s.depths.is_empty());
        assert!(s.dropped > 0);
    }
    #[test]
    fn profile_file_rotates_and_is_private() {
        use std::os::unix::fs::PermissionsExt;
        let root = std::env::temp_dir().join(format!(
            "webjit-profile-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir(&root).unwrap();
        let path = root.join("spans.jsonl");
        std::fs::write(&path, vec![b' '; MAX_LOG_BYTES as usize * 2]).unwrap();
        append(&path, &serde_json::json!({"name":"test"})).unwrap();
        assert!(root.join("spans.jsonl.1").exists());
        assert!(root.join("spans.jsonl.1").metadata().unwrap().len() <= MAX_LOG_BYTES);
        assert!(path.metadata().unwrap().len() < 100);
        assert_eq!(path.metadata().unwrap().permissions().mode() & 0o777, 0o600);
        std::fs::remove_dir_all(root).unwrap();
    }
}
