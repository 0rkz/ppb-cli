//! Alloy sol! bindings for PPB on-chain contracts.

use alloy::sol;

sol! {
    // ─── PPB Token (ERC-20) ────────────────────────────────
    #[sol(rpc)]
    interface IPPBToken {
        function balanceOf(address account) external view returns (uint256);
        function approve(address spender, uint256 amount) external returns (bool);
        function allowance(address owner, address spender) external view returns (uint256);
        function symbol() external view returns (string);
        function decimals() external view returns (uint8);
    }

    // ─── RelayRegistry ─────────────────────────────────────
    #[sol(rpc)]
    interface IRelayRegistry {
        struct RelayNode {
            address operator;
            uint256 stake;
            uint256 registeredAt;
            uint256 lastHeartbeat;
            uint256 totalMessages;
            uint256 slashCount;
            bytes32 peerId;
            string endpoint;
            string region;
            bool active;
        }

        function register(
            uint256 stake,
            bytes32 peerId,
            string calldata endpoint,
            string calldata region
        ) external;
        function deregister() external;
        function heartbeat(uint256 messagesSinceLastPing) external;
        function getRelay(address operator) external view returns (RelayNode memory);
        function isActive(address operator) external view returns (bool);
        function isHealthy(address operator) external view returns (bool);
        function getRelayCount() external view returns (uint256);
        function getActiveRelayCount() external view returns (uint256);

        function MINIMUM_STAKE() external view returns (uint256);
    }

    // ─── ValidatorRegistry ─────────────────────────────────
    #[sol(rpc)]
    interface IValidatorRegistry {
        struct Validator {
            address operator;
            uint256 stake;
            uint256 registeredAt;
            uint256 lastHeartbeat;
            uint256 heartbeatCount;
            uint256 missedHeartbeats;
            uint256 slashCount;
            uint8 tier;
            uint256 vpsScore;
            uint256 uptimeBps;
            string endpoint;
            bool active;
            uint256 lastClaimedEpoch;
        }

        function register(uint256 stake, string calldata endpoint) external;
        function deregister() external;
        function heartbeat() external;
        function getValidator(address operator) external view returns (Validator memory);
        function isHealthy(address operator) external view returns (bool);
        function getValidatorCount() external view returns (uint256);
        function getActiveValidatorCount() external view returns (uint256);
        function getPendingRewards(address operator) external view returns (uint256);
        function currentEpoch() external view returns (uint256);

        function MINIMUM_STAKE() external view returns (uint256);
    }
}
