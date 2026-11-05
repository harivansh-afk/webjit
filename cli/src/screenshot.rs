//! Opt-in viewport capture, shared by CLI, program execution and MCP.
use crate::surface::ChromeSurface;
use anyhow::{Context, Result};
use base64::Engine;
use bdu_core::Surface;
use serde_json::{json, Value};
use std::sync::Arc;
use tokio::sync::Mutex;

pub struct Shot {
    pub data: String,
    pub bytes: Vec<u8>,
    pub width: u32,
    pub height: u32,
    pub url: String,
}

pub fn disabled() -> bool {
    std::env::var("BDU_NO_SCREENSHOT").as_deref() == Ok("1")
}
pub fn always() -> bool {
    std::env::var("BDU_SCREENSHOT_ALWAYS").as_deref() == Ok("1")
}
pub type Pending = Arc<Mutex<Vec<Shot>>>;

pub fn callback(surface: Arc<ChromeSurface>, pending: Pending) -> bdu_program::Capture {
    Arc::new(move || {
        let surface = surface.clone();
        let pending = pending.clone();
        Box::pin(async move {
            if !disabled() {
                let shot = capture(&surface).await.map_err(|e| e.to_string())?;
                pending.lock().await.push(shot);
            }
            Ok(())
        })
    })
}

// Reused from self-check: capture the visual viewport, bounded to 1280 physical pixels.
fn screenshot_params(x: f64, y: f64, width: f64, height: f64, density: f64) -> Value {
    json!({"format":"jpeg", "quality":60, "captureBeyondViewport":false,
        "clip":{"x":x,"y":y,"width":width,"height":height,"scale":(1280.0 / (width * density)).min(1.0)}})
}

pub async fn capture(surface: &ChromeSurface) -> Result<Shot> {
    capture_quality(surface, 60).await
}
pub async fn capture_vision(surface: &ChromeSurface) -> Result<Shot> {
    capture_quality(surface, 70).await
}
async fn capture_quality(surface: &ChromeSurface, quality: u8) -> Result<Shot> {
    let metrics = surface.page.cmd("Page.getLayoutMetrics", json!({})).await?;
    let viewport = &metrics["cssVisualViewport"];
    let width = viewport["clientWidth"].as_f64().context("viewport width")?;
    let height = viewport["clientHeight"]
        .as_f64()
        .context("viewport height")?;
    let density = surface
        .page
        .eval("window.devicePixelRatio")
        .await?
        .as_f64()
        .filter(|v| v.is_finite() && *v > 0.0)
        .unwrap_or(1.0);
    let image = surface
        .page
        .cmd("Page.captureScreenshot", {
            let mut params = screenshot_params(
                viewport["pageX"].as_f64().unwrap_or(0.0),
                viewport["pageY"].as_f64().unwrap_or(0.0),
                width,
                height,
                density,
            );
            params["quality"] = json!(quality);
            params
        })
        .await?;
    let data = image["data"]
        .as_str()
        .context("screenshot data")?
        .to_owned();
    let bytes = base64::engine::general_purpose::STANDARD.decode(&data)?;
    // Read actual JPEG dimensions, including Chrome's device scale rounding.
    let (width, height) = jpeg_size(&bytes).context("JPEG dimensions")?;
    Ok(Shot {
        data,
        bytes,
        width,
        height,
        url: surface.url().await?,
    })
}

fn jpeg_size(bytes: &[u8]) -> Option<(u32, u32)> {
    if bytes.get(..2)? != [0xff, 0xd8] {
        return None;
    }
    let mut i = 2;
    while i + 4 <= bytes.len() {
        if bytes[i] != 0xff {
            return None;
        }
        let marker = bytes[i + 1];
        let len = u16::from_be_bytes([bytes[i + 2], bytes[i + 3]]) as usize;
        if len < 2 || i + 2 + len > bytes.len() {
            return None;
        }
        if matches!(marker, 0xc0..=0xc3 | 0xc5..=0xc7 | 0xc9..=0xcb | 0xcd..=0xcf) {
            let b = bytes.get(i + 5..i + 9)?;
            return Some((
                u16::from_be_bytes([b[2], b[3]]) as u32,
                u16::from_be_bytes([b[0], b[1]]) as u32,
            ));
        }
        i += 2 + len;
    }
    None
}

#[derive(Default)]
pub struct FailureDetector {
    previous: Option<(usize, String)>,
}
impl FailureDetector {
    pub fn observe(&mut self, step: usize, reason: &str) -> bool {
        // self-check's key ignores changing candidate hints. Include the failing step.
        let reason = reason.lines().next().unwrap_or(reason);
        let reason = reason.split(';').next().unwrap_or(reason);
        let key = [
            "expect failed:",
            "no element matches",
            "guard failed",
            "LookupError:",
        ]
        .iter()
        .find_map(|prefix| {
            reason
                .split_once(prefix)
                .map(|(_, target)| (*prefix, target))
        })
        .map(|(kind, target)| {
            // URL guard targets are patterns; the current URL may differ each time.
            let target = if kind == "expect failed:" && target.trim_start().starts_with("url ") {
                target
                    .rsplit_once(" does not match ")
                    .map_or(target, |(_, pattern)| pattern)
            } else {
                target
            };
            (step, format!("{kind}{target}"))
        });
        let repeated = key.is_some() && key == self.previous;
        self.previous = key;
        repeated
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn repeated_failure_requires_same_step_target_and_consecutive_failure() {
        let mut d = FailureDetector::default();
        assert!(!d.observe(2, "no element matches button X; candidates: Y"));
        assert!(d.observe(2, "no element matches button X; candidates: Z"));
        assert!(!d.observe(3, "no element matches button X"));
        assert!(!d.observe(3, "expect failed: text Y absent"));
        assert!(d.observe(3, "expect failed: text Y absent"));
        assert!(!d.observe(3, "program ended without return"));
        assert!(!d.observe(3, "expect failed: text Y absent"));
        assert!(!d.observe(
            4,
            "line 4: AssertionError: expect failed: url 'https://a' does not match '**/chart'"
        ));
        assert!(d.observe(4, "line 4: AssertionError: expect failed: url 'https://b' does not match '**/chart'\nstatement: changed source"));
        assert!(!d.observe(
            4,
            "expect failed: url 'https://b' does not match '**/other'"
        ));
    }
    #[test]
    fn viewport_scaling() {
        let p = screenshot_params(10.0, 900.0, 2560.0, 1440.0, 1.0);
        assert_eq!(p["clip"]["scale"], 0.5);
        assert_eq!(p["clip"]["y"], 900.0);
        assert_eq!(
            screenshot_params(0.0, 0.0, 800.0, 600.0, 2.0)["clip"]["scale"],
            0.8
        );
    }
}
