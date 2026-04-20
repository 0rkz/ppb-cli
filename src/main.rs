//! PPB Protocol CLI — node operator tool for relay/validator management.
//!
//! Usage:
//!   ppb-cli --key <PRIVATE_KEY> relay register --stake 100 --endpoint /ip4/1.2.3.4/tcp/4001 --region us-east-1
//!   ppb-cli relay status --address 0x...
//!   ppb-cli token balance

mod commands;
mod config;
mod contracts;
mod display;

use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "ppb-cli", version, about = "PPB Protocol node operator CLI")]
struct Cli {
    /// Private key (hex). Also reads PRIVATE_KEY env var.
    #[arg(long = "key", global = true, env = "PRIVATE_KEY", hide_env_values = true)]
    private_key: Option<String>,

    /// RPC URL. Also reads RPC_URL env var. Default: Arbitrum Sepolia public RPC.
    #[arg(long = "rpc", global = true, env = "RPC_URL")]
    rpc_url: Option<String>,

    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Relay node operations
    Relay {
        #[command(subcommand)]
        action: RelayAction,
    },
    /// Validator node operations
    Validator {
        #[command(subcommand)]
        action: ValidatorAction,
    },
    /// Indexer operations
    Indexer {
        #[command(subcommand)]
        action: IndexerAction,
    },
    /// PPB token operations
    Token {
        #[command(subcommand)]
        action: TokenAction,
    },
}

#[derive(Subcommand)]
enum RelayAction {
    /// Register as a relay node (requires PPB stake)
    Register {
        /// PPB amount to stake (minimum 100)
        #[arg(long)]
        stake: f64,
        /// Multiaddr connection endpoint (e.g. /ip4/1.2.3.4/tcp/4001)
        #[arg(long)]
        endpoint: String,
        /// Geographic region (e.g. us-east-1, eu-west-1)
        #[arg(long)]
        region: String,
    },
    /// Deregister relay node and withdraw stake
    Deregister,
    /// Show relay node status
    Status {
        /// Operator address to query (defaults to --key address)
        #[arg(long)]
        address: Option<String>,
    },
    /// Send a heartbeat transaction
    Heartbeat {
        /// Number of messages relayed since last heartbeat
        #[arg(long)]
        messages: u64,
    },
}

#[derive(Subcommand)]
enum ValidatorAction {
    /// Register as a validator node (requires PPB stake)
    Register {
        /// PPB amount to stake (minimum 200)
        #[arg(long)]
        stake: f64,
        /// Validator RPC endpoint URL
        #[arg(long)]
        endpoint: String,
        /// Geographic region (e.g. us-east-1, eu-west-1)
        #[arg(long)]
        region: String,
    },
    /// Deregister validator node and withdraw stake
    Deregister,
    /// Show validator node status
    Status {
        /// Operator address to query (defaults to --key address)
        #[arg(long)]
        address: Option<String>,
    },
}

#[derive(Subcommand)]
enum IndexerAction {
    /// Check indexer health status
    Status {
        /// Indexer URL (defaults to INDEXER_URL env or http://localhost:8080)
        #[arg(long)]
        url: Option<String>,
    },
}

#[derive(Subcommand)]
enum TokenAction {
    /// Show PPB token balance
    Balance {
        /// Address to query (defaults to --key address)
        #[arg(long)]
        address: Option<String>,
    },
    /// Approve a contract to spend PPB tokens
    Approve {
        /// Spender contract address
        #[arg(long)]
        spender: String,
        /// PPB amount to approve
        #[arg(long)]
        amount: f64,
    },
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Load .env file if present (non-fatal if missing)
    let _ = dotenvy::dotenv();

    let cli = Cli::parse();

    let config = config::Config::load(
        cli.private_key.as_deref(),
        cli.rpc_url.as_deref(),
    )?;

    match cli.command {
        Commands::Relay { action } => match action {
            RelayAction::Register { stake, endpoint, region } => {
                commands::relay::register(&config, stake, &endpoint, &region).await?;
            }
            RelayAction::Deregister => {
                commands::relay::deregister(&config).await?;
            }
            RelayAction::Status { address } => {
                commands::relay::status(&config, address.as_deref()).await?;
            }
            RelayAction::Heartbeat { messages } => {
                commands::relay::heartbeat(&config, messages).await?;
            }
        },
        Commands::Validator { action } => match action {
            ValidatorAction::Register { stake, endpoint, region } => {
                commands::validator::register(&config, stake, &endpoint, &region).await?;
            }
            ValidatorAction::Deregister => {
                commands::validator::deregister(&config).await?;
            }
            ValidatorAction::Status { address } => {
                commands::validator::status(&config, address.as_deref()).await?;
            }
        },
        Commands::Indexer { action } => match action {
            IndexerAction::Status { url } => {
                commands::indexer::status(&config, url.as_deref()).await?;
            }
        },
        Commands::Token { action } => match action {
            TokenAction::Balance { address } => {
                commands::token::balance(&config, address.as_deref()).await?;
            }
            TokenAction::Approve { spender, amount } => {
                commands::token::approve(&config, &spender, amount).await?;
            }
        },
    }

    Ok(())
}
