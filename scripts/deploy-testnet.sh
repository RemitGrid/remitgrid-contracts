#!/usr/bin/env bash
# Deploys the escrow contract to testnet and writes the ids to
# deployments/<network>.json.
#
# Identities are kept in the Stellar CLI's own key store, never in this repo;
# missing ones are generated and funded by Friendbot.
#
# Testnet only. The asset is a test USDC issued by the admin identity and
# wrapped in its Stellar Asset Contract (see docs/DECISIONS.md).
#
# Environment (all optional):
#   STELLAR_NETWORK  network name from the CLI config   (default: testnet)
#   ADMIN            identity that deploys and admins   (default: remitgrid-admin)
#   OPERATOR         identity the relay signs with      (default: remitgrid-operator)
#   USDC_ASSET       classic asset the escrow holds     (default: USDC:<admin address>)
#   WASM             a built wasm to deploy, such as CI's artifact
#                    (default: build here, which needs Stellar CLI 30.1.0)
set -euo pipefail

cd "$(dirname "$0")/.."

NETWORK="${STELLAR_NETWORK:-testnet}"
ADMIN="${ADMIN:-remitgrid-admin}"
OPERATOR="${OPERATOR:-remitgrid-operator}"
OUT="deployments/${NETWORK}.json"

if [ "$NETWORK" = "mainnet" ] || [ "$NETWORK" = "pubnet" ]; then
  echo "error: this script is for test networks only" >&2
  exit 1
fi

log() { printf '\n==> %s\n' "$*" >&2; }

# Prints the address of identity $1, generating and funding it if missing.
identity() {
  if ! stellar keys address "$1" >/dev/null 2>&1; then
    log "generating and funding identity $1"
    stellar keys generate "$1" --network "$NETWORK" --fund >/dev/null
  fi
  stellar keys address "$1"
}

if [ -z "${WASM:-}" ]; then
  log "building the contract"
  stellar contract build --locked
  WASM="target/wasm32v1-none/release/remitgrid_escrow.wasm"
fi

ADMIN_ADDRESS="$(identity "$ADMIN")"
OPERATOR_ADDRESS="$(identity "$OPERATOR")"

USDC_ASSET="${USDC_ASSET:-USDC:${ADMIN_ADDRESS}}"
log "deploying the Stellar Asset Contract for $USDC_ASSET"
if ! USDC_ID="$(stellar contract asset deploy --asset "$USDC_ASSET" \
  --source-account "$ADMIN" --network "$NETWORK" 2>/dev/null)"; then
  # Already deployed by an earlier run: the id is derived from the asset.
  USDC_ID="$(stellar contract id asset --asset "$USDC_ASSET" --network "$NETWORK")"
fi

log "deploying escrow from $WASM"
ESCROW_ID="$(stellar contract deploy --wasm "$WASM" \
  --source-account "$ADMIN" --network "$NETWORK" \
  -- --admin "$ADMIN_ADDRESS" --operator "$OPERATOR_ADDRESS" --asset "$USDC_ID")"

mkdir -p deployments
cat >"$OUT" <<JSON
{
  "network": "$NETWORK",
  "deployed_at": "$(date -u +%Y-%m-%dT%H:%M:%SZ)",
  "wasm_sha256": "$(sha256sum "$WASM" | cut -d' ' -f1)",
  "admin": "$ADMIN_ADDRESS",
  "operator": "$OPERATOR_ADDRESS",
  "usdc": { "asset": "$USDC_ASSET", "contract": "$USDC_ID" },
  "escrow": "$ESCROW_ID"
}
JSON
log "wrote $OUT"
cat "$OUT"
