// @related [test](medic-update/src/lib_test.rs)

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
  mut flags: Flags,
  context: &Context,
) -> AppResult<()> {
  match manifest.update {
    Some(test) => {
      medic_src::progress::set_total(progress, &test.steps, &flags);
      for step in test.steps {
        run(step, progress, &mut flags, context)?;
      }
      AppResult::Ok(())
    }
    None => AppResult::Err(Some("No update steps found in medic config.".into())),
  }
}
