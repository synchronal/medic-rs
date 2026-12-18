// @related [subject](medic-src/src/extra/env.rs)

use super::env::*;

#[test]
fn cwd() {
  let cwd = std::env::current_dir().unwrap();

  assert_eq!(
    subst("${CWD}/medic.toml").unwrap(),
    format!("{}/medic.toml", cwd.display())
  );
}

#[test]
fn env() {
  unsafe {
    std::env::set_var("MEDIC_ENV_TEST_VAR", "value");
  }

  assert_eq!(subst("a-${MEDIC_ENV_TEST_VAR}-b").unwrap(), "a-value-b");
}

#[test]
fn unknown_var() {
  assert_eq!(
    subst("${MEDIC_ENV_TEST_DOES_NOT_EXIST}").unwrap(),
    "${MEDIC_ENV_TEST_DOES_NOT_EXIST}"
  );
}

#[test]
fn unbraced_var() {
  unsafe {
    std::env::set_var("MEDIC_ENV_TEST_UNBRACED", "value");
  }

  assert_eq!(
    subst("$MEDIC_ENV_TEST_UNBRACED/medic.toml").unwrap(),
    "value/medic.toml"
  );
}

#[test]
fn default_value() {
  assert_eq!(
    subst("${MEDIC_ENV_TEST_DOES_NOT_EXIST:-fallback}/medic.toml").unwrap(),
    "fallback/medic.toml"
  );
}

#[test]
fn values_with_dollars_and_braces() {
  unsafe {
    std::env::set_var("MEDIC_ENV_TEST_DOLLAR", "has $dollar");
    std::env::set_var("MEDIC_ENV_TEST_BRACE", "has {brace}");
  }

  assert_eq!(
    subst("${MEDIC_ENV_TEST_DOLLAR} ${MEDIC_ENV_TEST_BRACE}").unwrap(),
    "has $dollar has {brace}"
  );
}

#[test]
fn values_are_not_expanded_again() {
  unsafe {
    std::env::set_var("MEDIC_ENV_TEST_INNER", "inner");
    std::env::set_var("MEDIC_ENV_TEST_OUTER", "$MEDIC_ENV_TEST_INNER ${MEDIC_ENV_TEST_INNER}");
    std::env::set_var("MEDIC_ENV_TEST_TILDE", "~/dir");
  }

  assert_eq!(
    subst("${MEDIC_ENV_TEST_OUTER}").unwrap(),
    "$MEDIC_ENV_TEST_INNER ${MEDIC_ENV_TEST_INNER}"
  );
  assert_eq!(subst("${MEDIC_ENV_TEST_TILDE}").unwrap(), "~/dir");
}

#[test]
fn tilde() {
  let home = std::env::home_dir().unwrap();

  assert_eq!(subst("~/medic.toml").unwrap(), format!("{}/medic.toml", home.display()));
  assert_eq!(subst("a/~/medic.toml").unwrap(), "a/~/medic.toml");
}

#[test]
fn plain() {
  assert_eq!(subst("no variables here").unwrap(), "no variables here");
}
