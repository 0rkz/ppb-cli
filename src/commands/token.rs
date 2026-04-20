//! PPB token commands: balance, approve.

use alloy::network::EthereumWallet;
use alloy::primitives::{Address, U256};
use alloy::providers::ProviderBuilder;
use alloy::signers::local::PrivateKeySigner;
use anyhow::{Context, Result};

use crate::config::Config;
use crate::contracts::IPPBToken;
use crate::display;

/// Query PPB token balance for an address.
pub async fn balance(config: &Config, address: Option<&str>) -> Result<()> {
    let provider = ProviderBuilder::new().on_http(config.rpc_url.parse()?);

    let target: Address = if let Some(addr) = address {
        addr.parse().context("Invalid address")?
    } else {
        let key = config.require_key()?;
        let signer: PrivateKeySigner = key.parse().context("Invalid private key")?;
        signer.address()
    };

    let token = IPPBToken::new(config.ppb_token, &provider);
    let balance = token.balanceOf(target).call().await.context("Failed to query balance")?;

    display::print_header("PPB Token Balance");
    display::print_row("Address:", &display::format_address(target));
    display::print_row("Balance:", &display::format_ppb(balance._0));
    display::print_row("Raw (wei):", &balance._0.to_string());

    // Show allowances for known spender contracts
    let relay_allowance = token
        .allowance(target, config.relay_registry)
        .call()
        .await
        .map(|r| r._0)
        .unwrap_or_default();
    let validator_allowance = token
        .allowance(target, config.validator_registry)
        .call()
        .await
        .map(|r| r._0)
        .unwrap_or_default();

    display::print_header("Allowances");
    display::print_row("RelayRegistry:", &display::format_ppb(relay_allowance));
    display::print_row("ValidatorRegistry:", &display::format_ppb(validator_allowance));

    println!();

    Ok(())
}

/// Approve a spender to transfer PPB tokens on behalf of the caller.
pub async fn approve(config: &Config, spender: &str, amount_ppb: f64) -> Result<()> {
    let key = config.require_key()?;
    let signer: PrivateKeySigner = key.parse().context("Invalid private key")?;
    let wallet = EthereumWallet::from(signer.clone());

    let provider = ProviderBuilder::new()
        .with_recommended_fillers()
        .wallet(wallet)
        .on_http(config.rpc_url.parse()?);

    let spender_addr: Address = spender.parse().context("Invalid spender address")?;
    let amount_wei = ppb_to_wei(amount_ppb);

    println!("  Approving PPB token transfer...");
    println!("  Spender:  {spender_addr}");
    println!("  Amount:   {}", display::format_ppb(amount_wei));

    let token = IPPBToken::new(config.ppb_token, &provider);
    let tx = token
        .approve(spender_addr, amount_wei)
        .send()
        .await
        .context("Failed to send approve tx")?;
    let receipt = tx.get_receipt().await.context("Approve tx not confirmed")?;

    println!("  tx: {}", receipt.transaction_hash);
    println!("  Approval set.");

    Ok(())
}

/// Convert a PPB float amount to U256 wei (18 decimals).
fn ppb_to_wei(ppb: f64) -> U256 {
    let wei = (ppb * 1e18) as u128;
    U256::from(wei)
}
