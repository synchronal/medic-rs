# Change log

## Unreleased

## 2.25.0

- Show the terminal's paused progress state while an interactive prompt
  waits for input.
- Expand the config path with `shellexpand` instead of `envsubst`,
  adding support for `$VAR`, `${VAR:-default}`, a leading `~`, and
  variables whose values contain `$`, `{` or `}`.

## 2.24.0

- Show overall progress in the terminal's tab, title bar or taskbar
  (`OSC 9;4`) on terminals that support it. Nested `doctor`, `audit`,
  `test`, and `update` steps are counted up front.

## 2.23.3

- When running in parallel, failed steps print their full output instead
  of only the last 5 lines.

## 2.23.2

- Fix issue where a failing check in a `{ doctor = {} }` step would not
  stop the run, so commands like `medic update` continued and exited
  successfully.

## 2.23.1

- Fix issue where `env` on a shell check would remove all other
  environment variables.

## 2.23.0

- Checks may force remedies to be run manually with `manual = true`.

## 2.22.0

- impl `std::ops::Residual` for `try_trait_v2` structs. This includes
  the additional declaration of the unstable `try_trait_v2_residual`
  feature.

## 2.21.1

- Remove unused try_trait_v2 from medic-run.
- Update deps.

## 2.21.1

- Handle panics from unexpected signals during prompt inputs. Exit
  instead.

## 2.21.0

- Update retrogress, to handle ^U or Alt+Backspace in prompts.

## 2.20.0

- Remedies inherit configured `env` from checks, steps, etc.
- Replace panics with errors.
- Replace `once_cell` with `OnceLock` from the standard library.
- Use edition 2024. Mark env mutation as unsafe.

## 2.19.3

- Update retrogress.
- Implement FromStr, AsRef, Display, Error traits where more appropriate
  than custom methods.

## 2.19.2

- Release arch-specific tarballs in addition to univeral binaries.

## 2.19.1

- Exit when `--apply-remedies` and `--interactive` when no remedy is
  present.
- Repeat prompt when entering `y` or `a` when no prompt is present.

## 2.19.0

- Remove extraneous trailing newline from `medic run`.
- Progress bars are truncated to width of terminal.
- Quitting from nested commands really really quits medic.
  - When running `update` in interactive mode and encountering a problem
    in a `doctor` check, attempting to quit would just continue on to
    the next check.
- Check remedies with `cd` option only apply the `cd` once.
- Introduce experimental `--parallel` flag which runs nested steps in
  parallel (max 5 concurrency). Very very experimental!
- Update `retrogress` to v1, including very experimental refactorings.

## 2.18.1

- Environment substitution skips any variable where the value includes
  `$` characters.

## 2.18.0

- Shell checks may force remedies to be run manually with
  `manual = true`.
- Default to dark theme when auto does not work.
- Exit 1 on interrupt.

## 2.17.0

- Use color themes more consistently throughout the project.
- Update dark-theme error color.
- Fix infinite recursion when auto-apply is set and the suggested remedy
  does not solve the problem.

## 2.16.0

- Failure to interact with the clipboard does not cause medic to fail.
- Consolidate clipboard interations & printing of remedies to runnable.

## 2.15.0

- Add light, dark, and auto color themes.

## 2.14.0

- Cascade config file to nested sub-commands.
- Capture interactive quit from nested sub-commands.

## 2.13.0

- Add `platform` configuration option to steps, checks, and shell
  actions. When present, limits the actions to the given platforms.

## 2.12.0

- Reduce noise when failures do not produce output.
- Interactive mode allows steps to be rerun.
- Tests without remedies are not recoverable in interactive mode.
- Fix spacing in interactive help.

## 2.11.0

- *Slightly* better handling of errors in interactive mode.
- Checks and steps print more complete error messages when executables
  are not found in PATH.

## 2.10.0

- Set `MEDIC_APPLY_REMEDIES` when running remedies from interactive
  mode.

## 2.9.2

- Update dependencies.

## 2.9.1

- Fix: applying a check remedy with a `cd` configuration would attempt
  to change directories twice, usually resulting in a directory not
  found error.

## 2.9.0

- Add `--apply-remedies` flag.

## 2.8.0

- Add `?` help option to interactive prompt.

## 2.7.0

- Fix potential panic in `medic outdated`.
- Add `--interactive` flag.

## 2.6.2

- Exclude variables that include `{}` characters when interpolating the
  manifest path.

## 2.6.1

- Reset cursor when interrupting commands with Ctrl-C.

## 2.6.0

- Add `env` configuration to checks, steps, and shell steps.

## 2.5.0

- Disable cursor when running steps or checks.

## 2.4.2

- Checks and shell steps include the `cd` option in remedies.

## 2.4.1

- Update deps.

## 2.4.0

- steps can be configured with `cd` to change directory.

## 2.3.0

- `medic run` accepts a `--cd` option.
- checks and shells actions can be configured via `cd` to change
  directories before running their commands.

## 2.2.0

- `medic init` can `--force` overwrite the config file.
- Include outdated in `medic init`

## 2.1.2

- Show STDERR from outdated checks in progress bar.
- Error handling when parsing outdated STDOUT.

## 2.1.1

- Checks and steps verify that their commands exist in PATH before
  running them.
- Catch more possible errors instead of panicking. Where panics may
  still be the best approach, prefer `expect` in place of `unwrap`.

## 2.1.0

- Adds `medic outdated`.
- Attempt to return error rather than panicking when unable to find the
  current working directory.

## 2.0.1

- Headers for sub-commands are printed to stderr, respecting changes to
  terminal width.

## 2.0.0

- Allow shell commands to run with `inline = true` to disable progress
  bars and inherit stdio directly from the parent medic process.
- Add `medic run` for executing arbitrary shell commands with consistent
  formatting, progress spinners.
- Use spinners for progress indicators for checks and steps.

#### Breaking Changes:

- Medic output uses spinners to track progress. Scripts that wrapped
  medic may not work with the new CLI output.

## 1.1.0

- Checks can specify arguments as a list.
- Steps can specify arguments as a list.

## 1.0.0

- Add `medic init` to generate an *almost* empty manifest file.
- Fix `--config` description in medic help.

#### Breaking Changes:

- Medic config file defaults to `${PWD}/.config/medic.toml`

## 0.5.0

- Extract all but core medic to external projects.

## 0.4.0

- Shell steps may include remedies.

## 0.3.1

- Split out rust check/step to separate project.
- `medic doctor` can run steps and shell steps.
- `medic test`, `medic update` can run checks.
- Checks/steps print `key: value` when running.
- Checks print output (include error description) prior to printing
  errors.

## 0.3.0

- Split `medic-src` (internal) from `medic-lib` (helpers for writing
  checks/steps in Rust) and release `medic-lib`.

## 0.2.1

- Run shell actions via `sh -c "command"` to allow for shell expansion.

## 0.2.0

- Steps and shell actions inherit STDIN from the parent shell.
- Add `output` config to checks. Defaults to `json`.
- Expand all ENV variables from parent shell when finding manifest
  files.
