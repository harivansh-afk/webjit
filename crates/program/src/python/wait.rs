//! Python wait.
use super::*;
impl Executor {
    pub(super) async fn wait_host(&mut self, args: &CallArgs) -> Result<Obj, String> {
        // Positional strings can be text, accessibility targets or CSS selectors.
        // Keyword text/url retain their documented meanings.
        let text_arg = arg(args, 0, "text").filter(|v| v.type_name() != "NoneType");
        let url = arg(args, 1, "url")
            .filter(|v| v.type_name() != "NoneType")
            .map(|v| {
                v.as_str()
                    .map(str::to_owned)
                    .ok_or("TypeError: url must be a string")
            })
            .transpose()?;
        let numeric = text_arg
            .filter(|v| v.as_str().is_none())
            .map(number)
            .transpose()?;
        let text = text_arg.and_then(|v| v.as_str().map(str::to_owned));
        if text.is_some() && url.is_some() {
            return Err("TypeError: wait accepts one text, target or url condition".into());
        }
        let seconds = arg(args, 2, "timeout")
            .filter(|v| v.type_name() != "NoneType")
            .map(number)
            .transpose()?;
        let ms = args
            .kwarg("ms")
            .filter(|v| v.type_name() != "NoneType")
            .map(number)
            .transpose()?;
        if numeric.is_some() as u8 + seconds.is_some() as u8 + ms.is_some() as u8 > 1 {
            return Err("TypeError: specify one wait duration: seconds, timeout or ms".into());
        }
        let duration = numeric
            .or(seconds)
            .or(ms.map(|n| n / 1000.0))
            .unwrap_or(self.expect_wait.as_secs_f64())
            .min(self.expect_wait.as_secs_f64());
        let budget = webjit_cdp::budget::scaled(Duration::from_secs_f64(duration));
        let deadline = Instant::now() + budget;
        if text.is_none() && url.is_none() {
            // A bare wait is readiness, never evidence of text, absence or a count.
            if budget.is_zero() {
                return Ok(Obj::bool(true));
            }
            tokio::time::timeout_at(deadline.into(), self.ready("wait", "page"))
                .await
                .map_err(|_| "TimeoutError: wait exceeded the readiness budget".to_string())??;
            self.tree = None;
            return Ok(Obj::bool(true));
        }
        let target = if args.arg(0).is_some() {
            text.as_deref()
                .and_then(|t| crate::parse_target(t).ok())
                .filter(|t| {
                    t.r#ref.is_some()
                        || matches!(
                            t.role.as_str(),
                            "button"
                                | "link"
                                | "textbox"
                                | "heading"
                                | "combobox"
                                | "checkbox"
                                | "radio"
                                | "main"
                                | "form"
                                | "article"
                                | "dialog"
                                | "list"
                                | "listitem"
                                | "table"
                                | "row"
                                | "cell"
                                | "paragraph"
                                | "status"
                        )
                })
        } else {
            None
        };
        let css = args.arg(0).is_some()
            && target.is_none()
            && text.as_ref().is_some_and(|t| {
                t.starts_with(['#', '.', '['])
                    || t.contains('>')
                    || t.contains('[')
                    || matches!(
                        t.as_str(),
                        "input"
                            | "textarea"
                            | "select"
                            | "time"
                            | "body"
                            | "div"
                            | "span"
                            | "h1"
                            | "h2"
                            | "a"
                    )
            });
        loop {
            let surface = self.surface.clone();
            let needle = url.as_ref().or(text.as_ref()).unwrap();
            let check = async {
                self.ready("wait", needle).await?;
                if url.is_some() {
                    let value = self.env(surface.url()).await?;
                    Ok(if needle.contains('*') {
                        crate::glob::matches(needle, &value)
                    } else {
                        value.contains(needle)
                    })
                } else if css {
                    Ok(!self.env(surface.find_css(needle)).await?.is_empty())
                } else {
                    let tree = self.env(surface.tree()).await?;
                    Ok(if let Some(t) = &target {
                        self.resolve_action(&tree, t).is_ok()
                    } else {
                        tree.root.text().contains(needle)
                    })
                }
            };
            let met: Result<bool, String> = if budget.is_zero() {
                check.await
            } else {
                tokio::time::timeout_at(deadline.into(), check)
                    .await
                    .map_err(|_| "TimeoutError: wait exceeded the readiness budget".to_string())?
            };
            if met? {
                self.guards.push(format!(
                    "wait {} {needle:?}",
                    if url.is_some() { "url" } else { "text/target" }
                ));
                self.tree = None;
                return Ok(Obj::bool(true));
            }
            if Instant::now() >= deadline {
                return Err(format!(
                    "TimeoutError: wait timeout: condition not met after {duration}s"
                ));
            }
            self.env(
                self.surface
                    .clone()
                    .wait_for_change(deadline.saturating_duration_since(Instant::now())),
            )
            .await?;
        }
    }

    pub(super) fn remember_json_urls(&self, value: &serde_json::Value, base: &str) {
        match value {
            serde_json::Value::String(s)
                if s.starts_with("http://") || s.starts_with("https://") || s.starts_with('/') =>
            {
                self.remember_hrefs(&format!("link -> {s}"), base)
            }
            serde_json::Value::Array(a) => {
                for v in a {
                    self.remember_json_urls(v, base);
                }
            }
            serde_json::Value::Object(o) => {
                for v in o.values() {
                    self.remember_json_urls(v, base);
                }
            }
            _ => (),
        }
    }
}
