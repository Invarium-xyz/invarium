//! Edge cases of the core building blocks: the named cast, violations and
//! the random generator.

use invarium::{Actors, Rng, Violation};
use soroban_sdk::Env;

#[test]
fn actors_wrap_indexes_and_names() {
    let env = Env::default();
    let actors = Actors::generate(&env, 3);
    assert_eq!(actors.len(), 3);
    assert_eq!(actors.get(0), actors.get(3));
    assert_eq!(actors.get(1), actors.get(4));
    assert_eq!(actors.get(255), actors.get(0)); // 255 % 3 == 0
    assert_eq!(actors.name(0), "alice");
    assert_eq!(actors.name(4), "bob");
    assert_eq!(actors.name_of(actors.get(2)), Some("carol"));
    assert_eq!(actors.iter().count(), 3);
}

#[test]
fn actors_name_of_a_stranger_is_none() {
    let env = Env::default();
    let actors = Actors::generate(&env, 2);
    let other = Actors::generate(&env, 1);
    assert_eq!(actors.name_of(other.get(0)), None);
}

#[test]
#[should_panic(expected = "supports 1 to 8 accounts")]
fn actors_refuse_an_empty_cast() {
    Actors::generate(&Env::default(), 0);
}

#[test]
#[should_panic(expected = "supports 1 to 8 accounts")]
fn actors_refuse_more_names_than_they_have() {
    Actors::generate(&Env::default(), 9);
}

#[test]
fn check_eq_reports_expected_and_actual() {
    assert!(Violation::check_eq("rule", "the total", 5, 5).is_ok());
    let v = Violation::check_eq("rule", "the total", 5, 7).unwrap_err();
    assert_eq!(v.invariant, "rule");
    assert_eq!(v.expected.as_deref(), Some("5"));
    assert_eq!(v.actual.as_deref(), Some("7"));
    assert_eq!(
        v.to_string(),
        "[rule] the total does not match the model (expected 5, got 7)"
    );
}

#[test]
fn violation_without_values_prints_only_the_message() {
    let v = Violation::new("rule", "something broke");
    assert_eq!(v.to_string(), "[rule] something broke");
}

#[test]
fn rng_ranges_stay_in_bounds() {
    let mut rng = Rng::new(7);
    for _ in 0..10_000 {
        assert!(rng.below(3) < 3);
        let v = rng.range_i128(-5, 5);
        assert!((-5..=5).contains(&v));
    }
    assert_eq!(rng.range_i128(4, 4), 4);
}

#[test]
fn rng_chance_extremes() {
    let mut rng = Rng::new(1);
    for _ in 0..1_000 {
        assert!(!rng.chance(0));
        assert!(rng.chance(100));
    }
}

#[test]
fn rng_different_seeds_differ() {
    let a = Rng::new(1).next_u64();
    let b = Rng::new(2).next_u64();
    assert_ne!(a, b);
}

#[test]
#[should_panic(expected = "needs n > 0")]
fn rng_below_zero_is_refused() {
    Rng::new(0).below(0);
}
