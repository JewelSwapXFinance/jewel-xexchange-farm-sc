// Unit tests for the pure unlock-schedule math in
// contexts::locked_token_types. These are the one piece of this contract that
// runs with no external xExchange call, so they can be checked deterministically.
//
// Covered: UnlockScheduleEx::get_total_percent, clear_unlockable_entries,
// reallocate_percentages, and UnlockSchedule::from.

use multiversx_sc::types::ManagedVec;
use multiversx_sc_scenario::api::StaticApi;

use jewel_xexchange_farm::contexts::locked_token_types::{
    UnlockMilestone, UnlockMilestoneEx, UnlockSchedule, UnlockScheduleEx, PERCENTAGE_TOTAL_EX,
};

fn schedule_ex(entries: &[(u64, u64)]) -> UnlockScheduleEx<StaticApi> {
    let mut v = ManagedVec::new();
    for (epoch, percent) in entries {
        v.push(UnlockMilestoneEx { unlock_epoch: *epoch, unlock_percent: *percent });
    }
    UnlockScheduleEx { unlock_milestones: v }
}

fn as_pairs(s: &UnlockScheduleEx<StaticApi>) -> Vec<(u64, u64)> {
    s.unlock_milestones.iter().map(|m| (m.unlock_epoch, m.unlock_percent)).collect()
}

#[test]
fn total_percent_sums_all_milestones() {
    assert_eq!(schedule_ex(&[]).get_total_percent(), 0);
    assert_eq!(schedule_ex(&[(10, 25_000), (20, 75_000)]).get_total_percent(), 100_000);
    assert_eq!(schedule_ex(&[(10, 10_000), (20, 10_000), (30, 10_000)]).get_total_percent(), 30_000);
}

#[test]
fn clear_removes_only_matured_front_entries() {
    let mut s = schedule_ex(&[(10, 25_000), (20, 25_000), (30, 25_000), (40, 25_000)]);
    s.clear_unlockable_entries(25); // epochs 10 and 20 are matured
    assert_eq!(as_pairs(&s), vec![(30, 25_000), (40, 25_000)]);
}

#[test]
fn clear_on_exact_epoch_boundary_is_inclusive() {
    let mut s = schedule_ex(&[(30, 50_000), (60, 50_000)]);
    s.clear_unlockable_entries(30); // <= current_epoch, so epoch 30 goes
    assert_eq!(as_pairs(&s), vec![(60, 50_000)]);
}

#[test]
fn clear_none_matured_keeps_all() {
    let mut s = schedule_ex(&[(100, 50_000), (200, 50_000)]);
    s.clear_unlockable_entries(50);
    assert_eq!(as_pairs(&s), vec![(100, 50_000), (200, 50_000)]);
}

#[test]
fn clear_all_matured_empties_schedule() {
    let mut s = schedule_ex(&[(10, 50_000), (20, 50_000)]);
    s.clear_unlockable_entries(999);
    assert_eq!(as_pairs(&s), vec![]);
    assert_eq!(s.get_total_percent(), 0);
}

#[test]
fn reallocate_is_noop_when_already_full() {
    let mut s = schedule_ex(&[(10, 40_000), (20, 60_000)]);
    s.reallocate_percentages();
    assert_eq!(as_pairs(&s), vec![(10, 40_000), (20, 60_000)]);
}

#[test]
fn reallocate_rescales_partial_total_back_to_full() {
    // Two 25% milestones remain after clearing: 50_000 total -> each doubles to 50_000.
    let mut s = schedule_ex(&[(30, 25_000), (40, 25_000)]);
    s.reallocate_percentages();
    assert_eq!(as_pairs(&s), vec![(30, 50_000), (40, 50_000)]);
    assert_eq!(s.get_total_percent(), PERCENTAGE_TOTAL_EX);
}

#[test]
fn reallocate_dumps_integer_remainder_on_last_milestone() {
    // 3 x 10_000 = 30_000. Each -> 10_000*100_000/30_000 = 33_333 (floored),
    // new_total 99_999, leftover 1 added to the last entry.
    let mut s = schedule_ex(&[(10, 10_000), (20, 10_000), (30, 10_000)]);
    s.reallocate_percentages();
    assert_eq!(as_pairs(&s), vec![(10, 33_333), (20, 33_333), (30, 33_334)]);
    assert_eq!(s.get_total_percent(), PERCENTAGE_TOTAL_EX);
}

#[test]
fn reallocate_drops_milestones_that_round_to_zero() {
    // 1 and 99_999: the tiny slice scales to 1*100_000/100_000 = 1 (kept), but
    // make it genuinely sub-unit: total 200_000 with a 1-unit slice -> 0, dropped.
    let mut s = schedule_ex(&[(10, 1), (20, 100_000), (30, 100_000)]);
    s.reallocate_percentages();
    // 1*100_000/200_001 = 0 -> dropped; the two big ones ~49_999 each, leftover to last.
    let pairs = as_pairs(&s);
    assert!(pairs.iter().all(|(e, _)| *e != 10), "zero-rounding milestone should be dropped");
    assert_eq!(s.get_total_percent(), PERCENTAGE_TOTAL_EX);
}

#[test]
fn clear_then_reallocate_is_exact_full_percent() {
    // Realistic path: 4 equal milestones, two mature, then reallocate.
    let mut s = schedule_ex(&[(10, 25_000), (20, 25_000), (30, 25_000), (40, 25_000)]);
    s.clear_unlockable_entries(20);
    s.reallocate_percentages();
    assert_eq!(s.get_total_percent(), PERCENTAGE_TOTAL_EX);
    assert_eq!(as_pairs(&s), vec![(30, 50_000), (40, 50_000)]);
}

#[test]
fn unlock_schedule_from_wraps_the_vec() {
    let mut v = ManagedVec::<StaticApi, UnlockMilestone>::new();
    v.push(UnlockMilestone { unlock_epoch: 7, unlock_percent: 100 });
    let s = UnlockSchedule::from(v);
    assert_eq!(s.unlock_milestones.len(), 1);
    assert_eq!(s.unlock_milestones.get(0).unlock_epoch, 7);
}
