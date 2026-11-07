//! Runtime parallel.
use super::*;
impl Executor {
    /// Independent reads use bounded owned tabs and the same navigation policy.
    pub(super) async fn parallel_read(
        &mut self,
        urls: &[String],
        target: &Target,
    ) -> Result<Vec<String>, String> {
        if urls.is_empty() || urls.len() > 64 {
            return Err("parallel_read needs 1 to 64 URLs".into());
        }
        let tabs = self
            .tabs
            .as_ref()
            .ok_or("parallel_read requires a browser tab factory")?;
        while self.pool.len() < urls.len().min(self.max_parallel) {
            self.pool.push(tabs.open().await.map_err(surface_error)?);
        }
        let sem = Semaphore::new(self.pool.len());
        let free = Mutex::new(self.pool.clone());
        let policy = self.navigation_policy.clone();
        let transition_observer = self.transition_observer.clone();
        let wait = self.expect_wait;
        let host_budget = self.host_budget.clone();
        let fetch_budget = self.fetch_budget.clone();
        let start = Instant::now();
        let results = join_all(urls.iter().map(|url| {
            let sem = &sem;
            let free = &free;
            let policy = policy.clone();
            let transition_observer = transition_observer.clone();
            let host_budget = host_budget.clone();
            let fetch_budget = fetch_budget.clone();
            async move {
                let _permit = sem.acquire().await.unwrap();
                let surface = free.lock().await.pop().unwrap();
                let mut sub = Executor::new(surface.clone()).with_expect_wait(wait);
                sub.host_budget = host_budget;
                sub.fetch_budget = fetch_budget;
                sub.navigation_policy = policy;
                sub.transition_observer = transition_observer;
                let result = async {
                    sub.primitive(&Stmt::Navigate { url: url.clone() }).await?;
                    sub.primitive(&Stmt::Read {
                        var: String::new(),
                        target: Some(target.clone()),
                        pattern: None,
                        all: false,
                        lines: false,
                    })
                    .await
                    .map(|v| v.unwrap_or_default())
                }
                .await;
                free.lock().await.push(surface);
                result
            }
        }))
        .await;
        self.env_ms += start.elapsed().as_millis() as u64;
        self.parallel_segments += urls.len() as u32;
        results.into_iter().collect()
    }
}
