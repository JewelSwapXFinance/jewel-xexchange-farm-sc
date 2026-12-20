# JewelSwap xExchange Farm

JewelSwap's auto-compounding yield-farming integration for [xExchange](https://xexchange.com)
LP positions on MultiversX. The contract wraps an xExchange farm: it zaps single- or
dual-token deposits into the pool's optimal ratio, enters and compounds the farm, manages
the XMEX energy/locking lifecycle, and distributes rewards.

This is the first JewelSwap contract released as open source.

**Mainnet:** [`erd1qqqqqqqqqqqqqpgq9slqavjm7pglxgzuskwlvnq53gnk02vndfysq95mpq`](https://explorer.multiversx.com/accounts/erd1qqqqqqqqqqqqqpgq9slqavjm7pglxgzuskwlvnq53gnk02vndfysq95mpq)

## Layout

```
jewel-xexchange-farm/
  src/
    lib.rs                     contract entrypoints (JewelXexchangeFarmContract)
    logic/zap.rs               optimal-deposit swap sizing (calc_optimal_deposit*)
    logic/farm_logic.rs        enter / exit / compound
    contexts/                  pair + locked-token (XMEX) view models
      locked_token_types.rs    unlock-schedule math (percent, clearing, reallocation)
    interactors/               typed proxies into xExchange pair / farm / energy factory
    storage.rs  config.rs  constants.rs  errors.rs  utils.rs
  tests/
    unlock_schedule_test.rs    11 tests — unlock-schedule math
    zap_math_test.rs            7 tests — optimal-deposit math (whitebox)
```

## Build

```bash
cd jewel-xexchange-farm
sc-meta all build          # produces output/jewel-xexchange-farm.{wasm,mxsc.json,abi.json}
```

## Test

```bash
cd jewel-xexchange-farm
cargo test                 # 18 tests
```

The suite covers the contract's pure, deterministic logic:

- **Unlock-schedule math** (`contexts::locked_token_types`): total-percent sums,
  clearing matured entries at the epoch boundary, and percentage reallocation
  (rescaling to the 100,000 base, integer-remainder handling, dropping milestones
  that round to zero).
- **Zap math** (`logic::zap`): `calc_optimal_deposit_a` / `calc_optimal_deposit` are
  exercised on a deployed instance (whitebox), asserting exact swap amounts and the
  core invariant — the optimal swap leaves the follow-up add-liquidity balanced to
  better than 1e-12, so no dust is stranded.

The farm/compound/reward endpoints are not unit-tested here: their behaviour is the
sequence of asynchronous calls into xExchange's pair, farm and energy-factory contracts,
which cannot be exercised without full mock implementations of those contracts. They are
validated on devnet and mainnet instead.

## Known limitation — XMEX early-unlock gas

Draining the deferred-unlock queue costs ~558M+ gas **per entry**, and the cost climbs
linearly, so `processPendingUnlocks` processes one entry per transaction and can still
approach the 600M network cap. The cost is incurred inside xExchange's energy-factory
`unlock_early` call, not in this contract's loop around it. Details, measurements and
timeline: [`UNLOCK-GAS-INVESTIGATION.md`](./UNLOCK-GAS-INVESTIGATION.md).

## License

See `LICENSE`. (Pending — to be set by JewelSwap before wider distribution.)
