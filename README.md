# ppb-cli -- Byte Protocol Node Operator CLI

Command-line tool for relay operators, validators, and publishers to interact with Byte Protocol smart contracts on Arbitrum.

## Features

- **Relay management** -- register, deregister, query status, send heartbeats
- **Validator management** -- register, deregister, query status
- **Indexer monitoring** -- check indexer health and sync status
- **Token operations** -- check PPB balance, manage approvals

## Installation

```bash
cargo build --release
```

The binary will be at `target/release/ppb-cli`.

## Configuration

| Variable | CLI Flag | Description | Default |
|---|---|---|---|
| `PRIVATE_KEY` | `--key` | Operator wallet private key (hex) | -- |
| `RPC_URL` | `--rpc` | Arbitrum RPC endpoint | Arbitrum Sepolia public RPC |
| `PPB_TOKEN` | -- | PPB token contract address | Sepolia deployment |
| `RELAY_REGISTRY` | -- | RelayRegistry contract address | Sepolia deployment |
| `VALIDATOR_REGISTRY` | -- | ValidatorRegistry contract address | Sepolia deployment |
| `INDEXER_URL` | -- | Indexer REST API URL | `http://localhost:8080` |

You can set these in a `.env` file in the working directory, or export them in your shell.

```bash
export PRIVATE_KEY=0xYOUR_HEX_PRIVATE_KEY
export RPC_URL=https://sepolia-rollup.arbitrum.io/rpc
```

> **Security**: Never commit your private key. Use `.env` files (excluded by `.gitignore`) or a secrets manager.

## Usage

### Relay Operations

```bash
# Register a relay node (stakes 100 PPB)
ppb-cli relay register --stake 100 --endpoint /ip4/1.2.3.4/tcp/4001 --region us-east-1

# Check relay status
ppb-cli relay status --address 0xYourOperatorAddress

# Send a heartbeat (report 42 messages relayed)
ppb-cli relay heartbeat --messages 42

# Deregister and withdraw stake
ppb-cli relay deregister
```

### Validator Operations

```bash
# Register a validator node (stakes 200 PPB)
ppb-cli validator register --stake 200 --endpoint https://validator.example.com:8545 --region eu-west-1

# Check validator status
ppb-cli validator status --address 0xYourOperatorAddress

# Deregister and withdraw stake
ppb-cli validator deregister
```

### Indexer Operations

```bash
# Check local indexer health
ppb-cli indexer status

# Check a specific indexer
ppb-cli indexer status --url https://indexer.example.com
```

### Token Operations

```bash
# Check PPB balance (uses --key address)
ppb-cli token balance

# Check balance for a specific address
ppb-cli token balance --address 0xSomeAddress

# Approve a contract to spend PPB tokens
ppb-cli token approve --spender 0xContractAddress --amount 500
```

### Global Flags

```bash
# Pass private key directly (overrides env)
ppb-cli --key 0xYOUR_KEY relay status

# Use a custom RPC endpoint
ppb-cli --rpc https://custom-rpc.example.com relay status
```

## Contract Addresses (Arbitrum Sepolia Testnet)

| Contract | Address |
|---|---|
| PPB Token | `0x37a86eD3ee87109ff8cF96B3fe45c70a2ebB69f3` |
| RelayRegistry | `0xFADfB804F76A4FBcB44ACf72519A403A9ff02618` |
| ValidatorRegistry | Not yet deployed |

## License

[MIT](LICENSE)
