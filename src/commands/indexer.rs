//! Indexer status command — queries the indexer REST API.

use anyhow::{Context, Result};
use serde::Deserialize;

use crate::config::Config;
use crate::display;

/// Deserialized response from the indexer `/health` endpoint.
#[derive(Debug, Deserialize)]
struct HealthResponse {
    status: String,
    #[serde(default)]
    version: Option<String>,
    #[serde(default)]
    uptime_secs: Option<u64>,
    #[serde(default)]
    last_scanned_block: Option<u64>,
    #[serde(default)]
    chain_head_block: Option<u64>,
}

/// Query the indexer /health endpoint and display status.
pub async fn status(config: &Config, url_override: Option<&str>) -> Result<()> {
    let base_url = url_override.unwrap_or(&config.indexer_url);
    let health_url = format!("{}/health", base_url.trim_end_matches('/'));

    display::print_header("Indexer Status");
    display::print_row("URL:", base_url);

    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(10))
        .build()?;

    let resp = client
        .get(&health_url)
        .send()
        .await
        .context("Failed to connect to indexer")?;

    let status_code = resp.status();
    display::print_row("HTTP Status:", &status_code.to_string());

    if !status_code.is_success() {
        println!();
        println!("  Indexer is unreachable or unhealthy.");
        return Ok(());
    }

    // Try to parse structured response; fall back to raw text
    let body = resp.text().await.context("Failed to read response body")?;

    match serde_json::from_str::<HealthResponse>(&body) {
        Ok(health) => {
            display::print_row("Status:", &health.status);

            if let Some(version) = &health.version {
                display::print_row("Version:", version);
            }
            if let Some(uptime) = health.uptime_secs {
                display::print_row("Uptime:", &display::format_duration_secs(uptime));
            }
            if let Some(scanned) = health.last_scanned_block {
                display::print_row("Last Scanned Block:", &scanned.to_string());
            }
            if let Some(head) = health.chain_head_block {
                display::print_row("Chain Head Block:", &head.to_string());
            }
            if let (Some(scanned), Some(head)) = (health.last_scanned_block, health.chain_head_block) {
                let lag = head.saturating_sub(scanned);
                display::print_row("Block Lag:", &lag.to_string());
            }
        }
        Err(_) => {
            display::print_row("Response:", &body);
        }
    }

    println!();

    Ok(())
}
