//! Validator node operator commands: register, deregister, status.

use alloy::network::EthereumWallet;
use alloy::primitives::Address;
use alloy::providers::ProviderBuilder;
use alloy::signers::local::PrivateKeySigner;
use anyhow::{Context, Result};

use crate::config::Config;
use crate::contracts::{IPPBToken, IValidatorRegistry};
use crate::display;

/// Register as a validator node. Stakes PPB and records endpoint on-chain.
pub async fn register(
    config: &Config,
    stake_ppb: f64,
    endpoint: &str,
    region: &str,
) -> Result<()> {
    let key = config.require_key()?;
    let signer: PrivateKeySigner = key.parse().context("Invalid private key")?;
    let wallet = EthereumWallet::from(signer.clone());
    let operator = signer.address();

    let provider = ProviderBuilder::new()
        .with_recommended_fillers()
        .wallet(wallet)
        .on_http(config.rpc_url.parse()?);

    let stake_wei = ppb_to_wei(stake_ppb);

    println!("  Registering validator node...");
    println!("  Operator:  {operator}");
    println!("  Stake:     {}", display::format_ppb(stake_wei));
    println!("  Endpoint:  {endpoint}");
    println!("  Region:    {region}");
    println!();

    // Step 1: Approve PPB transfer to ValidatorRegistry
    println!("  [1/2] Approving PPB stake transfer...");
    let token = IPPBToken::new(config.ppb_token, &provider);
    let approve_tx = token
        .approve(config.validator_registry, stake_wei)
        .send()
        .await
        .context("Failed to send approve tx")?;
    let approve_receipt = approve_tx
        .get_receipt()
        .await
        .context("Approve tx not confirmed")?;
    println!("         tx: {}", approve_receipt.transaction_hash);

    // Step 2: Register (ValidatorRegistry.register only takes stake + endpoint, no peerId/region)
    // Note: region is not stored on-chain in ValidatorRegistry — it's metadata only.
    println!("  [2/2] Registering in ValidatorRegistry...");
    let registry = IValidatorRegistry::new(config.validator_registry, &provider);

    // The contract register(uint256, string) — endpoint includes region info
    let full_endpoint = format!("{endpoint} [{region}]");
    let register_tx = registry
        .register(stake_wei, full_endpoint)
        .send()
        .await
        .context("Failed to send register tx")?;
    let register_receipt = register_tx
        .get_receipt()
        .await
        .context("Register tx not confirmed")?;
    println!("         tx: {}", register_receipt.transaction_hash);

    println!();
    println!("  Validator registered successfully.");

    Ok(())
}

/// Deregister validator node and withdraw stake.
pub async fn deregister(config: &Config) -> Result<()> {
    let key = config.require_key()?;
    let signer: PrivateKeySigner = key.parse().context("Invalid private key")?;
    let wallet = EthereumWallet::from(signer.clone());
    let operator = signer.address();

    let provider = ProviderBuilder::new()
        .with_recommended_fillers()
        .wallet(wallet)
        .on_http(config.rpc_url.parse()?);

    println!("  Deregistering validator node {operator}...");

    let registry = IValidatorRegistry::new(config.validator_registry, &provider);
    let tx = registry
        .deregister()
        .send()
        .await
        .context("Failed to send deregister tx")?;
    let receipt = tx.get_receipt().await.context("Deregister tx not confirmed")?;

    println!("  tx: {}", receipt.transaction_hash);
    println!("  Validator deregistered. Stake returned.");

    Ok(())
}

/// Query and display validator node status from on-chain state.
pub async fn status(config: &Config, address: Option<&str>) -> Result<()> {
    let provider = ProviderBuilder::new().on_http(config.rpc_url.parse()?);

    let operator: Address = if let Some(addr) = address {
        addr.parse().context("Invalid address")?
    } else {
        let key = config.require_key()?;
        let signer: PrivateKeySigner = key.parse().context("Invalid private key")?;
        signer.address()
    };

    let registry = IValidatorRegistry::new(config.validator_registry, &provider);

    let validator = registry
        .getValidator(operator)
        .call()
        .await
        .context("Failed to query validator status")?;

    let v = validator._0;
    let healthy = registry.isHealthy(operator).call().await.map(|r| r._0).unwrap_or(false);

    // Network stats
    let total_count = registry.getValidatorCount().call().await.map(|r| r._0).unwrap_or_default();
    let active_count = registry.getActiveValidatorCount().call().await.map(|r| r._0).unwrap_or_default();
    let current_epoch = registry.currentEpoch().call().await.map(|r| r._0).unwrap_or_default();
    let pending_rewards = registry.getPendingRewards(operator).call().await.map(|r| r._0).unwrap_or_default();

    display::print_header("Validator Node Status");

    if !v.active {
        display::print_row("Status:", "NOT REGISTERED");
        display::print_row("Operator:", &display::format_address(operator));
        println!();
        return Ok(());
    }

    let status_str = if healthy { "HEALTHY" } else { "DEGRADED (missed heartbeat)" };

    display::print_row("Status:", status_str);
    display::print_row("Operator:", &display::format_address(v.operator));
    display::print_row("Tier:", display::tier_name(v.tier));
    display::print_row("Stake:", &display::format_ppb(v.stake));
    display::print_row("VPS Score:", &display::format_bps(v.vpsScore));
    display::print_row("Uptime:", &display::format_bps(v.uptimeBps));
    display::print_row("Registered:", &display::format_timestamp(v.registeredAt));
    display::print_row("Last Heartbeat:", &display::format_timestamp(v.lastHeartbeat));
    display::print_row("Heartbeat Count:", &v.heartbeatCount.to_string());
    display::print_row("Missed Heartbeats:", &v.missedHeartbeats.to_string());
    display::print_row("Slash Count:", &v.slashCount.to_string());
    display::print_row("Endpoint:", &v.endpoint);
    display::print_row("Last Claimed Epoch:", &v.lastClaimedEpoch.to_string());
    display::print_row("Pending Rewards:", &display::format_ppb(pending_rewards));

    display::print_header("Network");
    display::print_row("Total Validators:", &total_count.to_string());
    display::print_row("Active Validators:", &active_count.to_string());
    display::print_row("Current Epoch:", &current_epoch.to_string());

    println!();

    Ok(())
}

/// Convert a PPB float amount to U256 wei (18 decimals).
fn ppb_to_wei(ppb: f64) -> alloy::primitives::U256 {
    let wei = (ppb * 1e18) as u128;
    alloy::primitives::U256::from(wei)
}
