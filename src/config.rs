//! Configuration — merges CLI flags, env vars, and defaults.

use alloy::primitives::Address;
use anyhow::{Context, Result};

/// Arbitrum Sepolia public RPC (testnet default).
const DEFAULT_RPC_URL: &str = "https://sepolia-rollup.arbitrum.io/rpc";
/// PPB token contract on Arbitrum Sepolia (deployed 2026-04-16).
const DEFAULT_PPB_TOKEN: &str = "0x37a86eD3ee87109ff8cF96B3fe45c70a2ebB69f3";
/// RelayRegistry contract on Arbitrum Sepolia (deployed 2026-04-16).
const DEFAULT_RELAY_REGISTRY: &str = "0xFADfB804F76A4FBcB44ACf72519A403A9ff02618";
/// ValidatorRegistry placeholder -- not yet deployed on Sepolia.
const DEFAULT_VALIDATOR_REGISTRY: &str = "0x0000000000000000000000000000000000000000";
/// Default local indexer URL.
const DEFAULT_INDEXER_URL: &str = "http://localhost:8080";

/// Runtime configuration for the CLI, merging CLI flags, env vars, and defaults.
#[derive(Debug, Clone)]
pub struct Config {
    /// Operator private key (hex). `None` for read-only commands.
    pub private_key: Option<String>,
    /// JSON-RPC URL for the target chain.
    pub rpc_url: String,
    /// PPB ERC-20 token contract address.
    pub ppb_token: Address,
    /// RelayRegistry contract address.
    pub relay_registry: Address,
    /// ValidatorRegistry contract address.
    pub validator_registry: Address,
    /// Indexer REST API base URL.
    pub indexer_url: String,
}

impl Config {
    /// Build config from CLI args (clap already merged env vars) + defaults.
    pub fn load(private_key: Option<&str>, rpc_url: Option<&str>) -> Result<Self> {
        let private_key = private_key.map(String::from);

        let rpc_url = rpc_url
            .map(String::from)
            .unwrap_or_else(|| DEFAULT_RPC_URL.to_string());

        let ppb_token: Address = std::env::var("PPB_TOKEN")
            .unwrap_or_else(|_| DEFAULT_PPB_TOKEN.to_string())
            .parse()
            .context("Invalid PPB_TOKEN address")?;

        let relay_registry: Address = std::env::var("RELAY_REGISTRY")
            .unwrap_or_else(|_| DEFAULT_RELAY_REGISTRY.to_string())
            .parse()
            .context("Invalid RELAY_REGISTRY address")?;

        let validator_registry: Address = std::env::var("VALIDATOR_REGISTRY")
            .unwrap_or_else(|_| DEFAULT_VALIDATOR_REGISTRY.to_string())
            .parse()
            .context("Invalid VALIDATOR_REGISTRY address")?;

        let indexer_url = std::env::var("INDEXER_URL")
            .unwrap_or_else(|_| DEFAULT_INDEXER_URL.to_string());

        Ok(Self {
            private_key,
            rpc_url,
            ppb_token,
            relay_registry,
            validator_registry,
            indexer_url,
        })
    }

    /// Return the private key or bail if not set. Used by write commands.
    pub fn require_key(&self) -> Result<&str> {
        self.private_key
            .as_deref()
            .ok_or_else(|| anyhow::anyhow!("Private key required. Use --key or set PRIVATE_KEY env var."))
    }
}
