// @related [subject](medic-src/src/progress/mod.rs)

use super::*;
use crate::shipit::UpdateConfig;
use crate::step::DoctorConfig;
use std::path::PathBuf;

fn write_manifest(name: &str, contents: &str) -> PathBuf {
  let dir = std::env::temp_dir().join(format!("medic-progress-{}-{name}", std::process::id()));
  let _ = std::fs::remove_dir_all(&dir);
  std::fs::create_dir_all(&dir).unwrap();
  let path = dir.join("medic.toml");
  std::fs::write(&path, contents).unwrap();
  path
}

fn flags(config_path: PathBuf) -> Flags {
  Flags {
    config_path,
    ..Flags::default()
  }
}

#[test]
fn counted_counts_once() {
  let counted = Counted::default();

  assert_eq!(counted.get_or_count(|| 3), 3);
  assert_eq!(counted.get_or_count(|| 5), 3);
}

#[test]
fn counted_recount_returns_change() {
  let counted = Counted::default();
  counted.get_or_count(|| 3);

  assert_eq!(counted.recount(5), 2);
  assert_eq!(counted.recount(1), -4);
  assert_eq!(counted.get_or_count(|| 9), 1);
}

#[test]
fn counted_recount_without_count_returns_all() {
  assert_eq!(Counted::default().recount(4), 4);
}

#[test]
fn counted_is_shared_by_clones() {
  let counted = Counted::default();
  let clone = counted.clone();
  counted.get_or_count(|| 2);

  assert_eq!(clone.get_or_count(|| 7), 2);
}

#[test]
fn counted_is_ignored_by_eq() {
  let config = DoctorConfig::default();
  config.counted.get_or_count(|| 2);

  assert_eq!(config, DoctorConfig::default());
}

#[test]
fn counts_nested_steps() {
  let manifest = write_manifest(
    "nested-steps",
    r#"
[test]
checks = [
  { name = "one", shell = "true" },
  [
    { name = "two", shell = "true" },
    { name = "three", shell = "true" },
  ],
]
"#,
  );

  assert_eq!(
    count_section(&flags(manifest), |manifest| manifest.test.map(|test| test.checks)),
    3
  );
}

#[test]
fn counts_nested_sections() {
  let manifest = write_manifest(
    "nested-sections",
    r#"
[doctor]
checks = [
  { name = "one", shell = "true" },
  { name = "two", shell = "true" },
]

[update]
steps = [
  { name = "pull", shell = "true" },
  { doctor = {} },
]
"#,
  );

  assert_eq!(UpdateConfig::default().count(&flags(manifest)), 3);
}

#[test]
fn counts_missing_section_as_zero() {
  let manifest = write_manifest("missing-section", "[test]\nchecks = []\n");

  assert_eq!(DoctorConfig::default().count(&flags(manifest)), 0);
}

#[test]
fn counts_unreadable_manifest_as_zero() {
  let path = std::env::temp_dir().join(format!("medic-progress-{}-absent.toml", std::process::id()));

  assert_eq!(DoctorConfig::default().count(&flags(path)), 0);
}

#[test]
fn keeps_nested_section_count_until_recounted() {
  let manifest = write_manifest(
    "recount",
    "[doctor]\nchecks = [\n  { name = \"one\", shell = \"true\" },\n]\n",
  );
  let flags = flags(manifest.clone());
  let config = DoctorConfig::default();
  assert_eq!(config.count(&flags), 1);

  std::fs::write(
    &manifest,
    "[doctor]\nchecks = [\n  { name = \"one\", shell = \"true\" },\n  { name = \"two\", shell = \"true\" },\n]\n",
  )
  .unwrap();

  assert_eq!(config.count(&flags), 1);
}
