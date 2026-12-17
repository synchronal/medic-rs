// @related [test](medic-src/src/progress/progress_test.rs)

#[cfg(test)]
mod progress_test;

use crate::AppResult;
use crate::cli::Flags;
use crate::config::Manifest;
use crate::runnable::Runnable;
use retrogress::ProgressBar;
use std::sync::{Arc, Mutex};

pub fn new(flags: &Flags) -> ProgressBar {
  if flags.parallel {
    let parallel = retrogress::Parallel::new().failure_output(retrogress::FailureOutput::Full);
    retrogress::ProgressBar::new(Box::new(parallel))
  } else {
    retrogress::ProgressBar::new(retrogress::Sync::boxed())
  }
}

/// Sets the terminal progress total to the number of steps `runnables` will run.
pub fn set_total<R: Runnable>(progress: &mut ProgressBar, runnables: &[R], flags: &Flags) {
  progress.set_total(count(runnables, flags));
}

/// How many progress bars running `runnables` finishes.
pub fn count<R: Runnable>(runnables: &[R], flags: &Flags) -> usize {
  runnables.iter().map(|runnable| runnable.count(flags)).sum()
}

/// Counts the steps in a section of the manifest at `flags.config_path`,
/// or 0 when it can't be read.
pub fn count_section<R: Runnable>(flags: &Flags, section: impl FnOnce(Manifest) -> Option<Vec<R>>) -> usize {
  match Manifest::new(&flags.config_path) {
    AppResult::Ok(manifest) => section(manifest).map_or(0, |runnables| count(&runnables, flags)),
    _ => 0,
  }
}

/// A nested section's last step count, so the total can be corrected if
/// the section changes before it runs, such as after a `git pull`. Shared
/// by clones; ignored by equality.
#[derive(Clone, Debug, Default)]
pub struct Counted(Arc<Mutex<Option<usize>>>);

impl Counted {
  /// The last count, from `count` if there isn't one.
  pub fn get_or_count(&self, count: impl FnOnce() -> usize) -> usize {
    *self.0.lock().unwrap().get_or_insert_with(count)
  }

  /// Replaces the last count with `count`, returning the change in total
  /// (all of `count` if never counted).
  pub fn recount(&self, count: usize) -> isize {
    let previous = self.0.lock().unwrap().replace(count).unwrap_or(0);
    count as isize - previous as isize
  }
}

impl PartialEq for Counted {
  fn eq(&self, _other: &Self) -> bool {
    true
  }
}

impl Eq for Counted {}
