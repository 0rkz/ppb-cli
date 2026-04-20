//! Relay node operator commands: register, deregister, status, heartbeat.

use alloy::network::EthereumWallet;
use alloy::primitives::{Address, FixedBytes, U256};
use alloy::providers::ProviderBuilder;
use alloy::signers::local::PrivateKeySigner;
use anyhow::{Context, Result};

use crate::config::Config;
use crate::contracts::{IPPBToken, IRelayRegistry};
use crate::display;

/// Register as a relay node. Stakes PPB and records endpoint/region on-chain.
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

    // Convert PPB float to wei (18 decimals)
    let stake_wei = ppb_to_wei(stake_ppb);

    // Peer ID: hash of operator address (simplified — real relay derives from libp2p keypair)
    let peer_id = FixedBytes::from(alloy::primitives::keccak256(operator.as_slice()));

    println!("  Registering relay node...");
    println!("  Operator:  {operator}");
    println!("  Stake:     {}", display::format_ppb(stake_wei));
    println!("  Endpoint:  {endpoint}");
    println!("  Region:    {region}");
    println!();

    // Step 1: Approve PPB transfer to RelayRegistry
    println!("  [1/2] Approving PPB stake transfer...");
    let token = IPPBToken::new(config.ppb_token, &provider);
    let approve_tx = token
        .approve(config.relay_registry, stake_wei)
        .send()
        .await
        .context("Failed to send approve tx")?;
    let approve_receipt = approve_tx
        .get_receipt()
        .await
        .context("Approve tx not confirmed")?;
    println!("         tx: {}", approve_receipt.transaction_hash);

    // Step 2: Register
    println!("  [2/2] Registering in RelayRegistry...");
    let registry = IRelayRegistry::new(config.relay_registry, &provider);
    let register_tx = registry
        .register(stake_wei, peer_id, endpoint.to_string(), region.to_string())
        .send()
        .await
        .context("Failed to send register tx")?;
    let register_receipt = register_tx
        .get_receipt()
        .await
        .context("Register tx not confirmed")?;
    println!("         tx: {}", register_receipt.transaction_hash);

    println!();
    println!("  Relay registered successfully.");

    Ok(())
}

/// Deregister relay node and withdraw stake.
pub async fn deregister(config: &Config) -> Result<()> {
    let key = config.require_key()?;
    let signer: PrivateKeySigner = key.parse().context("Invalid private key")?;
    let wallet = EthereumWallet::from(signer.clone());
    let operator = signer.address();

    let provider = ProviderBuilder::new()
        .with_recommended_fillers()
        .wallet(wallet)
        .on_http(config.rpc_url.parse()?);

    println!("  Deregistering relay node {operator}...");

    let registry = IRelayRegistry::new(config.relay_registry, &provider);
    let tx = registry
        .deregister()
        .send()
        .await
        .context("Failed to send deregister tx")?;
    let receipt = tx.get_receipt().await.context("Deregister tx not confirmed")?;

    println!("  tx: {}", receipt.transaction_hash);
    println!("  Relay deregistered. Stake returned.");

    Ok(())
}

/// Query and display relay node status from on-chain state.
pub async fn status(config: &Config, address: Option<&str>) -> Result<()> {
    let provider = ProviderBuilder::new().on_http(config.rpc_url.parse()?);

    let operator: Address = if let Some(addr) = address {
        addr.parse().context("Invalid address")?
    } else {
        let key = config.require_key()?;
        let signer: PrivateKeySigner = key.parse().context("Invalid private key")?;
        signer.address()
    };

    let registry = IRelayRegistry::new(config.relay_registry, &provider);

    let relay = registry
        .getRelay(operator)
        .call()
        .await
        .context("Failed to query relay status")?;

    let node = relay._0;
    let healthy = registry.isHealthy(operator).call().await.map(|r| r._0).unwrap_or(false);

    // Network stats
    let total_count = registry.getRelayCount().call().await.map(|r| r._0).unwrap_or_default();
    let active_count = registry.getActiveRelayCount().call().await.map(|r| r._0).unwrap_or_default();

    display::print_header("Relay Node Status");

    if !node.active {
        display::print_row("Status:", "NOT REGISTERED");
        display::print_row("Operator:", &display::format_address(operator));
        println!();
        return Ok(());
    }

    let status_str = if healthy { "HEALTHY" } else { "DEGRADED (missed heartbeat)" };

    display::print_row("Status:", status_str);
    display::print_row("Operator:", &display::format_address(node.operator));
    display::print_row("Stake:", &display::format_ppb(node.stake));
    display::print_row("Registered:", &display::format_timestamp(node.registeredAt));
    display::print_row("Last Heartbeat:", &display::format_timestamp(node.lastHeartbeat));
    display::print_row("Total Messages:", &node.totalMessages.to_string());
    display::print_row("Slash Count:", &node.slashCount.to_string());
    display::print_row("Peer ID:", &format!("{}", node.peerId));
    display::print_row("Endpoint:", &node.endpoint);
    display::print_row("Region:", &node.region);

    display::print_header("Network");
    display::print_row("Total Relays:", &total_count.to_string());
    display::print_row("Active Relays:", &active_count.to_string());

    println!();

    Ok(())
}

/// Send a heartbeat transaction reporting messages relayed.
pub async fn heartbeat(config: &Config, messages: u64) -> Result<()> {
    let key = config.require_key()?;
    let signer: PrivateKeySigner = key.parse().context("Invalid private key")?;
    let wallet = EthereumWallet::from(signer.clone());

    let provider = ProviderBuilder::new()
        .with_recommended_fillers()
        .wallet(wallet)
        .on_http(config.rpc_url.parse()?);

    println!("  Sending heartbeat (messages: {messages})...");

    let registry = IRelayRegistry::new(config.relay_registry, &provider);
    let tx = registry
        .heartbeat(U256::from(messages))
        .send()
        .await
        .context("Failed to send heartbeat tx")?;
    let receipt = tx.get_receipt().await.context("Heartbeat tx not confirmed")?;

    println!("  tx: {}", receipt.transaction_hash);
    println!("  Heartbeat recorded.");

    Ok(())
}

/// Convert a PPB float amount to U256 wei (18 decimals).
fn ppb_to_wei(ppb: f64) -> U256 {
    // Multiply by 1e18, handle as integer to avoid float precision issues for whole numbers
    let wei = (ppb * 1e18) as u128;
    U256::from(wei)
}
