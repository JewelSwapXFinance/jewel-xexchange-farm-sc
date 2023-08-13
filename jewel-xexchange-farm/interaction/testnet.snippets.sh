PROXY=https://testnet-gateway.multiversx.com
CHAIN_ID="T"
WALLET="./wallets/shard0-test1.pem"
ADDRESS=$(mxpy data load --key=address-testnet)
BYTECODE="./output/jewel-xexchange-farm.wasm"
######################################################################
DEPLOY_GAS_LIMIT=150000000

ENERGY_FACTORY_ADDRESS="erd1qqqqqqqqqqqqqpgq887a04xhpjnuzwrn5pfhygxtptf43q4l295qu982yv"
ENERGY_FACTORY_ADDRESS_HEX="0x$(mxpy wallet bech32 --decode ${ENERGY_FACTORY_ADDRESS})"

FEE_COLLECTOR_ADDRESS="erd1qqqqqqqqqqqqqpgqeatzcksgacmpf0wq0lmcmhsv9mqgpjtt295q85ygk4"
FEE_COLLECTOR_ADDRESS_HEX="0x$(mxpy wallet bech32 --decode ${FEE_COLLECTOR_ADDRESS})"

LOCKED_TOKEN_WRAPPER_ADDRESS="erd1qqqqqqqqqqqqqpgq9ej9vcnr38l69rgkc735kgv0qlu2ptrsd8ssu9rwtu"
LOCKED_TOKEN_WRAPPER_ADDRESS_HEX="0x$(mxpy wallet bech32 --decode ${LOCKED_TOKEN_WRAPPER_ADDRESS})"

ENERGY_UPDATE_ADDRESS="erd1qqqqqqqqqqqqqpgqqns0u3hw0e3j0km9h77emuear4xq7k7fd8ss0cwgja"
ENERGY_UPDATE_ADDRESS_HEX="0x$(mxpy wallet bech32 --decode ${ENERGY_UPDATE_ADDRESS})"

######################################################################
deploy() {
    mxpy --verbose contract deploy  --bytecode=${BYTECODE} --recall-nonce --pem=${WALLET} --send --proxy=${PROXY} --chain=${CHAIN_ID} \
    --outfile="deploy-testnet.interaction.json" \
    --gas-limit=${DEPLOY_GAS_LIMIT} \
    --metadata-payable-by-sc \
    --arguments ${ENERGY_FACTORY_ADDRESS_HEX} ${FEE_COLLECTOR_ADDRESS_HEX} ${LOCKED_TOKEN_WRAPPER_ADDRESS_HEX} ${ENERGY_UPDATE_ADDRESS_HEX}

    ADDRESS=$(mxpy data parse --file="deploy-testnet.interaction.json" --expression="data['contractAddress']")
    mxpy data store --key=address-testnet --value=${ADDRESS}
}

upgrade() {
    mxpy --verbose contract upgrade ${ADDRESS} --bytecode=${BYTECODE} --recall-nonce --pem=${WALLET} --send --proxy=${PROXY} --chain=${CHAIN_ID} \
    --outfile="upgrade.json" \
    --gas-limit=${DEPLOY_GAS_LIMIT} \
    --metadata-payable-by-sc \
    --arguments ${ENERGY_FACTORY_ADDRESS_HEX} ${FEE_COLLECTOR_ADDRESS_HEX} ${LOCKED_TOKEN_WRAPPER_ADDRESS_HEX} ${ENERGY_UPDATE_ADDRESS_HEX}
}

getWrappedLockedTokenId() {
    mxpy --verbose contract query ${ADDRESS} --proxy=${PROXY} --function="getWrappedLockedTokenId"
}

getLockOptions() {
    mxpy --verbose contract query ${ADDRESS} --proxy=${PROXY} --function="getLockOptions"
}
