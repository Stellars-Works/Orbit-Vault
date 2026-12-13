# Soroban escrow upgrade

The asset parameter now accepts a token contract Address. Only the owner can contribute, and the owner can withdraw when the goal is met or the target date arrives. Cadence is informational, not automatic scheduling.

This change targets a fresh testnet deployment, not an in-place upgrade of existing state. Amounts are integers in the token's smallest units. Use trusted standard Stellar asset contracts only.

## Verification

Run `cargo test --workspace` from the repository root. Review the token balance assertions and negative cases before deploying.

The frontend and backend remain local demo flows; they are not connected to this contract yet. No deployment or testnet transaction is claimed. Before any real-fund usage, address storage TTL extension/restoration, contract security review, and wallet integration. Tests added in this branch have not been independently executed at authoring time.
