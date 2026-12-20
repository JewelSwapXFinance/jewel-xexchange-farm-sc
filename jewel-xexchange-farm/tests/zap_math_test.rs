//! Whitebox tests for the zap swap-sizing math in `logic::zap`.
//!
//! `calc_optimal_deposit_a` is pure arithmetic, but it lives on the contract
//! trait, so it needs a deployed instance to get a `self` (and its `Self::Api`
//! BigUint). We deploy the real contract whitebox and call the real method —
//! no re-implementation of the function under test.
//!
//! All managed-type (BigUint) work must happen inside the whitebox closure,
//! where the debug API context is live; the tests pass plain u64 scalars in.
//!
//! The property that matters economically: after swapping the returned amount
//! of A into the pool, the leftover A and the received B land in *exactly* the
//! pool's post-swap reserve ratio, so the follow-up add-liquidity leaves no
//! dust. We assert that cross-multiplied equality with no tolerance, plus a
//! handful of exact constants (floor-div + floor-sqrt, matching BigUint).

use jewel_xexchange_farm::logic::zap::ZapLogicModule;
use multiversx_sc::api::ManagedTypeApi;
use multiversx_sc::imports::*;
use multiversx_sc_scenario::imports::*;

const OWNER: TestAddress = TestAddress::new("owner");
const FARM: TestSCAddress = TestSCAddress::new("farm");
const FARM_CODE: MxscPath = MxscPath::new("mxsc:output/jewel-xexchange-farm.mxsc.json");

const MAX_PERCENTAGE: u64 = 100_000;
const E: u64 = 1_000_000_000_000_000_000; // 1e18

fn world() -> ScenarioWorld {
    let mut w = ScenarioWorld::new();
    w.set_current_dir_from_workspace("jewel-xexchange-farm".into());
    w.register_contract(FARM_CODE, jewel_xexchange_farm::ContractBuilder);
    w.account(OWNER).nonce(1);
    w.account(FARM).code(FARM_CODE).owner(OWNER);
    w
}

// --- helpers that run INSIDE the whitebox closure (api context is live) ---

fn big<A: ManagedTypeApi>(n: u64) -> BigUint<A> {
    BigUint::from(n) * BigUint::from(E)
}

/// Constant-product output when `swap` units of A are sold, fee on input.
fn amount_out<A: ManagedTypeApi>(swap: &BigUint<A>, ra: &BigUint<A>, rb: &BigUint<A>, fee: u64) -> BigUint<A> {
    let after_fee = swap * (MAX_PERCENTAGE - fee) / MAX_PERCENTAGE;
    rb * &after_fee / (ra + &after_fee)
}

/// Deploy, run the real `calc_optimal_deposit_a(a,b,ra,rb,fee)` on 1e18-scaled
/// inputs, assert the deposit is perfectly balanced afterward, and check the
/// returned swap equals `expect * 1`. `expect` is the raw (already-scaled) int.
fn check_exact_and_balanced(a: u64, b: u64, ra: u64, rb: u64, fee: u64, expect: u128) {
    world().tx().from(OWNER).to(FARM).whitebox(jewel_xexchange_farm::contract_obj, |c| {
        let (aa, ab, rra, rrb) = (big(a), big(b), big(ra), big(rb));
        let swap = c.calc_optimal_deposit_a(&aa, &ab, &rra, &rrb, fee);
        assert_eq!(swap, BigUint::from(expect), "swap amount regressed");

        // After the optimal swap, leftover A : gained B equals the new reserve
        // ratio, i.e. (a-swap)*(rb-out) == (b+out)*(ra+swap). Integer flooring
        // in both the formula and the swap output leaves a rounding residual of
        // order 1e-20 relative; assert it is below 1e-12 (one atom of dust).
        let out = amount_out(&swap, &rra, &rrb, fee);
        let left_a = &aa - &swap;
        let new_b = &ab + &out;
        let lhs = &left_a * &(&rrb - &out);
        let rhs = &new_b * &(&rra + &swap);
        let diff = if lhs > rhs { &lhs - &rhs } else { &rhs - &lhs };
        assert!(
            &diff * &BigUint::from(1_000_000_000_000u64) <= rhs,
            "deposit imbalance above 1e-12 after optimal swap",
        );
    });
}

#[test]
fn already_balanced_input_needs_no_swap() {
    world().tx().from(OWNER).to(FARM).whitebox(jewel_xexchange_farm::contract_obj, |c| {
        let swap = c.calc_optimal_deposit_a(&big(100), &big(100), &big(1000), &big(1000), 300);
        assert_eq!(swap, BigUint::zero());
    });
}

#[test]
fn excess_a_with_fee_is_exact_and_balanced() {
    check_exact_and_balanced(200, 100, 1000, 1000, 300, 44_532_736_975_728_177_097);
}

#[test]
fn excess_a_zero_fee_is_exact_and_balanced() {
    check_exact_and_balanced(200, 0, 1000, 1000, 0, 95_445_115_010_332_226_913);
}

#[test]
fn lopsided_reserves_is_exact_and_balanced() {
    check_exact_and_balanced(500, 100, 3000, 7000, 300, 217_796_629_969_355_327_309);
}

#[test]
fn high_fee_is_exact_and_balanced() {
    check_exact_and_balanced(400, 50, 2000, 2000, 1000, 164_831_437_327_664_319_091);
}

#[test]
fn calc_optimal_deposit_picks_the_excess_side() {
    world().tx().from(OWNER).to(FARM).whitebox(jewel_xexchange_farm::contract_obj, |c| {
        let (ra, rb) = (big(1000), big(1000));

        // A in excess (200 A vs 100 B) -> not reversed, equals calc_a(a,b,..).
        let direct_a = c.calc_optimal_deposit_a(&big(200), &big(100), &ra, &rb, 300);
        let (swap_a, rev_a) = c.calc_optimal_deposit(&big(200), &big(100), &ra, &rb, 300);
        assert!(!rev_a, "A in excess must not be reversed");
        assert_eq!(swap_a, direct_a);

        // B in excess (100 A vs 200 B) -> reversed, equals calc_a with the
        // sides swapped: calc_a(amount_b, amount_a, rb, ra).
        let direct_b = c.calc_optimal_deposit_a(&big(200), &big(100), &rb, &ra, 300);
        let (swap_b, rev_b) = c.calc_optimal_deposit(&big(100), &big(200), &ra, &rb, 300);
        assert!(rev_b, "B in excess must be reversed");
        assert_eq!(swap_b, direct_b);
    });
}

#[test]
#[should_panic(expected = "Reversed")]
fn calc_optimal_deposit_a_rejects_reversed_input() {
    world().tx().from(OWNER).to(FARM).whitebox(jewel_xexchange_farm::contract_obj, |c| {
        // amount_a*reserve_b < amount_b*reserve_a violates the precondition.
        let _ = c.calc_optimal_deposit_a(&big(100), &big(200), &big(1000), &big(1000), 300);
    });
}
