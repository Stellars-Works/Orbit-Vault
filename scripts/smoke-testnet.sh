#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
identity="smoke-test"
# Disposable testnet identity only; do not print or export its secret.
stellar keys generate "$identity" --network testnet --fund
account=$(stellar keys address "$identity")
asset=$(cd testnet && node --input-type=module -e 'import {Asset, Networks} from "@stellar/stellar-sdk"; console.log(Asset.native().contractId(Networks.TESTNET))')
contract=$(stellar contract deploy --source "$identity" --network testnet --wasm "target/wasm32v1-none/release/goal_vault.wasm")
[[ "$contract" =~ ^C[A-Z2-7]{55}$ ]]
echo "Testnet contract: $contract"
echo "Commit: $(git rev-parse HEAD)"
deadline=$(( $(date +%s) + 3600 ))
invoke() {
  stellar contract invoke --id "$contract" --source "$identity" --network testnet -- "$@"
}
id=$(invoke create_vault --owner "$account" --title "Smoke goal" --asset "$asset" --target_amount 10000000 --target_date "$deadline" --cadence WEEKLY | tr -d '"\r\n')
invoke contribute --vault_id "$id" --contributor "$account" --amount 10000000
invoke withdraw --vault_id "$id" --owner "$account"
invoke get_vault --vault_id "$id"
echo "Testnet lifecycle smoke commands completed for $contract"
