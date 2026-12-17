// @related [test](medic-test/src/lib_test.rs)

#![cfg_attr(feature = "strict", deny(warnings))]

pub mod cli;

#[cfg(test)]
mod lib_test;

use medic_src::AppResult;
use medic_src::cli::Flags;
use medic_src::config::Manifest;
use medic_src::context::Context;
use medic_src::runnable::run;

pub fn run_steps(
  manifest: Manifest,
  progress: &mut retrogress::ProgressBar,
  flags: Flags,
  context: &Context,
) -> AppResult<()> {
  match manifest.test {
    Some(test) => {
      let mut flags = flags.clone();
      flags.recoverable = false;

      medic_src::progress::set_total(progress, &test.checks, &flags);
      for check in test.checks {
        run(check, progress, &mut flags, context)?;
      }
      AppResult::Ok(())
    }
    None => AppResult::Err(Some("No test checks found in medic config.".into())),
  }
}
