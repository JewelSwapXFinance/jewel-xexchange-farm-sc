PROXY=https://gateway.multiversx.com
CHAIN_ID="1"
WALLET="./wallets/wallet.pem"
# ADDRESS=$(mxpy data load --key=address-mainnet)
BYTECODE="./output/jewel-xexchange-farm.wasm"
######################################################################

DEPLOY_GAS_LIMIT=150000000

deploy() {
    mxpy contract deploy  --bytecode=${BYTECODE} --recall-nonce --pem=${WALLET} --send --proxy=${PROXY} --chain=${CHAIN_ID} \
    --outfile="deploy-mainnet.interaction.json" \
    --gas-limit=${DEPLOY_GAS_LIMIT} \
    --metadata-payable-by-sc
    
    ADDRESS=$(cat "deploy-mainnet.interaction.json" | jq -r '.["contractAddress"]')

    mxpy data store --key=address-mainnet --value=${ADDRESS}

    echo ""
    echo "Smart contract address: ${ADDRESS}"
}

upgrade() {
    # echo "${ADDRESS}"
    mxpy --verbose contract upgrade "erd1qqqqqqqqqqqqqpgq9slqavjm7pglxgzuskwlvnq53gnk02vndfysq95mpq" --bytecode=${BYTECODE} --recall-nonce --pem=${WALLET} --send --outfile="upgrade.json" --proxy=${PROXY} --chain=${CHAIN_ID} \
    --gas-limit=${DEPLOY_GAS_LIMIT} \
    --metadata-payable-by-sc
}

NEW_ADDRESS="erd1rzv9c5wps2e78lpdq6pf9qkx5wlkr2yceuynmsd98hm3gtp8vmuse6y69m"
NEW_ADDRESS_ONLY_HEX="$(mxpy wallet bech32 --decode ${NEW_ADDRESS})"
transferOwnerShipBackToWorking() {
    mxpy --verbose tx new --receiver "erd1qqqqqqqqqqqqqpgq9slqavjm7pglxgzuskwlvnq53gnk02vndfysq95mpq" \
    --recall-nonce --ledger --ledger-account-index 0 \
    --guardian erd1h4lz5wqr2hmh87502fqtjg5af7yh97wusk5fa3a2ktgkx9a0t84qj5v9dv \
    --guardian-service-url https://tools.multiversx.com/guardian \
    --guardian-2fa-code 927250 --version 2 --options 3 \
    --gas-limit=6000000 \
    --data="ChangeOwnerAddress@${NEW_ADDRESS_ONLY_HEX}" \
    --send --proxy=${PROXY} --chain=${CHAIN_ID}
}

LEDGER_ADDRESS="erd1yd9ncw6fh62ses6xrnptqdwg462dx7w3evtzrhp87klaja08k56s5t6aqp"
LEDGER_ADDRESS_ONLY_HEX="$(mxpy wallet bech32 --decode ${LEDGER_ADDRESS})"
transferOwnerShip() {
    mxpy --verbose tx new --receiver "erd1qqqqqqqqqqqqqpgq9slqavjm7pglxgzuskwlvnq53gnk02vndfysq95mpq" \
    --recall-nonce --pem=${WALLET} \
    --gas-limit=6000000 \
    --data="ChangeOwnerAddress@${LEDGER_ADDRESS_ONLY_HEX}" \
    --send --proxy=${PROXY} --chain=${CHAIN_ID}
}

ADMIN_ADDRESS="erd1rzv9c5wps2e78lpdq6pf9qkx5wlkr2yceuynmsd98hm3gtp8vmuse6y69m"
ADMIN_ADDRESS_ONLY_HEX="$(mxpy wallet bech32 --decode ${ADMIN_ADDRESS})"

addAdmins() {
    mxpy --verbose tx new --receiver "erd1qqqqqqqqqqqqqpgq9slqavjm7pglxgzuskwlvnq53gnk02vndfysq95mpq" \
    --recall-nonce --ledger --ledger-account-index 0 \
    --gas-limit=60000000 \
    --data="addAdmins@${ADMIN_ADDRESS_ONLY_HEX}" \
    --send --proxy=${PROXY} --chain=${CHAIN_ID}
}

upgradeLedger() {
    mxpy --verbose contract upgrade erd1qqqqqqqqqqqqqpgq9slqavjm7pglxgzuskwlvnq53gnk02vndfysq95mpq --recall-nonce --bytecode=${BYTECODE} --ledger --ledger-account-index 0 --send --proxy=${PROXY} --chain=${CHAIN_ID} \
    --outfile="upgrade.json" \
    --metadata-payable-by-sc  \
    --guardian erd1h4lz5wqr2hmh87502fqtjg5af7yh97wusk5fa3a2ktgkx9a0t84qj5v9dv \
    --guardian-service-url https://tools.multiversx.com/guardian \
    --guardian-2fa-code 797958 --version 2 --options 3 \
    --gas-limit=${DEPLOY_GAS_LIMIT}
}

claimDevRewards() {
    mxpy --verbose tx new --receiver "erd1qqqqqqqqqqqqqpgq9slqavjm7pglxgzuskwlvnq53gnk02vndfysq95mpq" \
    --recall-nonce --ledger --ledger-account-index 0 \
    --data "ClaimDeveloperRewards" \
    --guardian erd1h4lz5wqr2hmh87502fqtjg5af7yh97wusk5fa3a2ktgkx9a0t84qj5v9dv \
    --guardian-service-url https://tools.multiversx.com/guardian \
    --guardian-2fa-code 082338 --version 2 --options 3 \
    --gas-limit=60000000 \
    --send --proxy=${PROXY} --chain=${CHAIN_ID}
}
