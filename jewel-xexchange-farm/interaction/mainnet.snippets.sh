PROXY=https://gateway.multiversx.com
CHAIN_ID="1"
WALLET="../wallets/shard1-odin.pem"
ADDRESS=$(mxpy data load --key=address-mainnet)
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
    echo "${ADDRESS}"
    mxpy --verbose contract upgrade ${ADDRESS} --bytecode=${BYTECODE} --recall-nonce --pem=${WALLET} --send --outfile="upgrade.json" --proxy=${PROXY} --chain=${CHAIN_ID} \
    --gas-limit=${DEPLOY_GAS_LIMIT} \
    --metadata-payable-by-sc
}
