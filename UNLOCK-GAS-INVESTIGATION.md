# `unlock_early` gas investigation — xExchange farm

**Status:** resolved upstream. Unlocks drain again after xExchange's November
token-unstake fix. The notes below are kept as a record of the investigation.
**Last updated:** 2026-12-20
**Contract:** `erd1qqqqqqqqqqqqqpgq9slqavjm7pglxgzuskwlvnq53gnk02vndfysq95mpq`

> **Update 2026-12-20.** This is no longer an open problem. xExchange upgraded the
> token-unstake contract on 2026-11-19, which cleared the early-unlock gas deadlock
> described below. Since then unlocks go through: ten consecutive
> `processPendingUnlocks` calls on 2026-12-16 each succeeded, one entry per
> transaction. The call still runs close to the 600M cap, so the queue is drained one
> entry at a time by design (`DEFAULT_PENDING_UNLOCK_BATCH = 1`), but it clears. The
> historical analysis from September is kept below for the record.

---

## The one number that explains everything

**A single `unlock_early` into the xExchange energy factory costs ~558,000,000 gas** —
93% of the 600,000,000 network per-transaction cap, for one call.

Every symptom below follows from that. It is not a batching problem and it was never
fixable by splitting work differently on our side.

---

## Timeline

| Date | Code | What happened |
|---|---|---|
| 2026-01-12 | `370b0fa4` | `compound` starts reverting `not enough gas` on 8 of 11 farms, daily, for ~8 months |
| 2026-09-03 | `dbbfe10f` | Deferral upgrade: `unlock_early` moved out of `compound` into a queue. **Compound fixed — 11/11 farms.** Compound drops to ~57M gas (deferring farms) / ~20M (non-deferring) |
| 2026-09-03 | `dbbfe10f` | `processPendingUnlocks` reverts on the 8-entry queue — the known residual risk, hit on the first attempt |
| 2026-09-03 | `e31900bd` | `count` upgrade: `processPendingUnlocks(opt_count)`, default 1, tail-drain via `swap_remove`. **Drains 5 of 8, then jams.** |

Upgrade transactions: `55e743e6…` (dbbfe10f), `613334d6…` (e31900bd).

---

## The measurement

Six consecutive `processPendingUnlocks` calls, one queue entry each, admin wallet
`erd1c5wkn5…`, all within a few minutes:

| # | gas used | % of cap | XMEX in that entry | tx |
|---|---|---|---|---|
| 1 | 558,273,592 | 93.0% | 46,926,147 | `31eba387…` |
| 2 | 567,219,484 | 94.5% | 4,581,130 | `f15ad84e…` |
| 3 | 576,294,424 | 96.0% | 252,379,697 | `4ebf7ddf…` |
| 4 | 585,388,364 | 97.6% | 1,045,848 | `f157619d…` |
| 5 | 594,560,854 | 99.1% | 3,792,529 | `30f99aa1…` |
| 6 | **600,000,000 — FAIL** | over | 2,805,175 | `664c7732…` |
| 7 | **600,000,000 — FAIL** (retry ~2 min later) | over | 2,805,175 | `7c489171…` |

**+9,073,000 gas per successful unlock**, dead linear.

### What the numbers rule out

- **Not the XMEX amount.** Call 3 unlocked 252M XMEX for 576M gas; call 4 unlocked
  1.05M XMEX for *more* gas (585M). No correlation.
- **Not queue length.** Exactly one entry is processed per transaction regardless of
  how many remain. `VecMapper::get` / `swap_remove` on the tail are O(1).
- **Not our storage.** The SC's token set is unchanged before and after: 4 XMEX nonces
  (`-50`, `-51`, `-52`, `-5b`) and 22 distinct ESDT entries.
- **Not transient.** Retrying two minutes later failed identically at the cap.

### What that leaves

Per-account state **inside the xExchange energy factory** that grows with each
`unlock_early` this SC performs. The failing transactions produce **zero SC results** —
they die before the energy-factory call returns — so the cost is inside that call, not
in our loop around it.

---

## Current state

- **3 entries stuck**, holding **22,873,402 XMEX** (18,891,408 + 1,176,817 + 2,805,175).
- Every compound run adds **one entry per deferring farm — 8/day**.
- The queue drains at most ~5 consecutive entries before jamming, and the ceiling falls
  as the counter climbs.
- **No funds at risk.** The SC holds ~40.15B XMEX at nonce 91 against a few tens of
  millions queued. The XMEX is held, just not unlocked.

---

## Next steps, in order

1. **Does the counter reset at the epoch boundary?**
   One `processPendingUnlocks` after the next rollover. Costs ~0.006 EGLD and decides
   whether this is a daily-capacity problem or a permanent one. Nothing else should be
   built until this is known. Current epoch when jammed: **2226**.

2. **Ask xExchange.** 558M gas for one `unlock_early` is almost certainly a pathological
   path they would recognise on sight. Worth asking before designing around it.

3. **Reconsider whether we call `unlock_early` at all.** If the call cannot be made cheap,
   the fix is architectural — don't early-unlock XMEX in this flow — rather than another
   round of batching. Both previous upgrades moved the same out-of-gas one step downstream.

---

## Gotchas worth keeping

- **`count=1` is the ceiling, not a safe minimum.** The in-code comment on
  `DEFAULT_PENDING_UNLOCK_BATCH` still frames it as a conservative floor; correct that
  before committing.
- **MetaESDT balances:** `api.multiversx.com/accounts/<sc>/nfts?search=XMEX` reports
  **zero**. Use `gateway.multiversx.com/address/<sc>/esdt`, which shows the real 40.15B.
- **`compound` is permissionless** (`require_active()` only), so any funded wallet can
  trigger it. `processPendingUnlocks` is owner/admin.
- Backend calls `processPendingUnlocks` with no arguments; the optional `count` keeps
  that working and takes 1.
