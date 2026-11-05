//! Read JSONL evidence cases from stdin; use the exact production request builder.
use serde_json::{json, Value};
use std::io::{self, BufRead};
use std::time::{Duration, Instant};
#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let http = reqwest::Client::builder()
        .timeout(Duration::from_secs(10))
        .build()?;
    let key = std::env::var("OPENAI_API_KEY")?;
    for line in io::stdin().lock().lines() {
        let case: Value = serde_json::from_str(&line?)?;
        let requirements: Vec<String> = serde_json::from_value(case["requirements"].clone())?;
        let reads: Vec<(String, String)> = serde_json::from_value(case["reads"].clone())?;
        let guards: Vec<String> = serde_json::from_value(case["guards"].clone())?;
        let body = webjit_verify::request(
            case["goal"].as_str().unwrap(),
            &requirements,
            &reads,
            &guards,
            case["final_brief"].as_str().unwrap(),
        );
        let start = Instant::now();
        let result = http
            .post("https://api.openai.com/v1/decisions")
            .bearer_auth(&key)
            .json(&body)
            .send()
            .await?
            .error_for_status()?
            .json::<Value>()
            .await?;
        println!(
            "{}",
            json!({"task":case["task"],"judge_b":case["judge_b"],"latency_ms":start.elapsed().as_secs_f64()*1000.0,"request":body,"response":result})
        );
    }
    Ok(())
}
