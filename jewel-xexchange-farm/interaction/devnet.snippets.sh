PROXY=https://devnet-gateway.multiversx.com
CHAIN_ID="D"
WALLET="./wallets/shard1-odin.pem"
ADDRESS=$(mxpy data load --key=address-devnet)
######################################################################
DEPLOY_GAS_LIMIT=150000000

ENERGY_FACTORY_ADDRESS="erd1qqqqqqqqqqqqqpgqp6qrf7yp4l25c08384vgdghz7wz0f60h0n4s0m88l4"
ENERGY_FACTORY_ADDRESS_HEX="0x$(mxpy wallet bech32 --decode ${ENERGY_FACTORY_ADDRESS})"

FEE_COLLECTOR_ADDRESS="erd1qqqqqqqqqqqqqpgq82pd37ra5vqnsaq5cc50ll073gzm4ahx0n4s793d9d"
FEE_COLLECTOR_ADDRESS_HEX="0x$(mxpy wallet bech32 --decode ${FEE_COLLECTOR_ADDRESS})"

LOCKED_TOKEN_WRAPPER_ADDRESS="erd1qqqqqqqqqqqqqpgq9ej9vcnr38l69rgkc735kgv0qlu2ptrsd8ssu9rwtu"
LOCKED_TOKEN_WRAPPER_ADDRESS_HEX="0x$(mxpy wallet bech32 --decode ${LOCKED_TOKEN_WRAPPER_ADDRESS})"

ENERGY_UPDATE_ADDRESS="erd1qqqqqqqqqqqqqpgqqns0u3hw0e3j0km9h77emuear4xq7k7fd8ss0cwgja"
ENERGY_UPDATE_ADDRESS_HEX="0x$(mxpy wallet bech32 --decode ${ENERGY_UPDATE_ADDRESS})"

EXIT_PENALTY_PERCENT=10000

######################################################################
deploy() {
    mxpy --verbose contract deploy  --project=${PROJECT} --recall-nonce --pem=${WALLET} --send --proxy=${PROXY} --chain=${CHAIN_ID} \
    --outfile="deploy-devnet.interaction.json" \
    --gas-limit=${DEPLOY_GAS_LIMIT} \
    --metadata-payable-by-sc \
    --arguments ${ENERGY_FACTORY_ADDRESS_HEX} ${FEE_COLLECTOR_ADDRESS_HEX} ${LOCKED_TOKEN_WRAPPER_ADDRESS_HEX} ${ENERGY_UPDATE_ADDRESS_HEX} ${EXIT_PENALTY_PERCENT}

    ADDRESS=$(mxpy data parse --file="deploy-devnet.interaction.json" --expression="data['contractAddress']")
    mxpy data store --key=address-devnet --value=${ADDRESS}
}

upgrade() {
    mxpy --verbose contract upgrade ${ADDRESS} --project=${PROJECT} --recall-nonce --pem=${WALLET} --send --proxy=${PROXY} --chain=${CHAIN_ID} \
    --outfile="upgrade.json" \
    --gas-limit=${DEPLOY_GAS_LIMIT} \
    --metadata-payable-by-sc \
    --arguments ${ENERGY_FACTORY_ADDRESS_HEX} ${FEE_COLLECTOR_ADDRESS_HEX} ${LOCKED_TOKEN_WRAPPER_ADDRESS_HEX} ${ENERGY_UPDATE_ADDRESS_HEX} ${EXIT_PENALTY_PERCENT}
}

getWrappedLockedTokenId() {
    mxpy --verbose contract query ${ADDRESS} --proxy=${PROXY} --function="getWrappedLockedTokenId"
}

getLockOptions() {
    mxpy --verbose contract query ${ADDRESS} --proxy=${PROXY} --function="getLockOptions"
}
