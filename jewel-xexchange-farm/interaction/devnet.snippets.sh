PROXY=https://devnet-gateway.multiversx.com
CHAIN_ID="D"
WALLET="../wallets/devnet.pem"
ADDRESS=$(mxpy data load --key=address-devnet)
BYTECODE="./output/jewel-xexchange-farm.wasm"
######################################################################

DEPLOY_GAS_LIMIT=150000000

deploy() {
    mxpy contract deploy  --bytecode=${BYTECODE} --recall-nonce --pem=${WALLET} --send --proxy=${PROXY} --chain=${CHAIN_ID} \
    --outfile="deploy-devnet.interaction.json" \
    --gas-limit=${DEPLOY_GAS_LIMIT} \
    --metadata-payable-by-sc
    
    ADDRESS=$(cat "deploy-devnet.interaction.json" | jq -r '.["contractAddress"]')

    mxpy data store --key=address-devnet --value=${ADDRESS}

    echo ""
    echo "Smart contract address: ${ADDRESS}"
}

upgrade() {
    echo "${ADDRESS}"
    mxpy --verbose contract upgrade ${ADDRESS} --bytecode=${BYTECODE} --recall-nonce --pem=${WALLET} --send --outfile="upgrade.json" --proxy=${PROXY} --chain=${CHAIN_ID} \
    --gas-limit=${DEPLOY_GAS_LIMIT} \
    --metadata-payable-by-sc
}
