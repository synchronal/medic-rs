// @related [test](medic-src/src/extra/env_test.rs)

use crate::error::MedicError;

/// Expands a leading `~` and environment variables (`$VAR`, `${VAR}`,
/// `${VAR:-default}`). If unset, `CWD` is the current directory; other
/// unknown variables are left as is.
pub fn subst(string: &str) -> Result<String, MedicError> {
  shellexpand::full_with_context(string, home_dir, lookup)
    .map(|expanded| expanded.into_owned())
    .map_err(|err| err.to_string().into())
}

fn home_dir() -> Option<String> {
  std::env::home_dir()?.into_os_string().into_string().ok()
}

fn lookup(name: &str) -> Result<Option<String>, MedicError> {
  match std::env::var(name) {
    Ok(value) => Ok(Some(value)),
    Err(_) if name == "CWD" => Ok(Some(std::env::current_dir()?.into_os_string().into_string()?)),
    Err(_) => Ok(None),
  }
}
