# src changelist

The source of the round `no-browser-is-heeded-by-a-tool-s-own-flow`. Each new test is seen failing over the source before it, or over a fault planted for it where it pins what holds already.

## CHANGE: `mock/crates/homma-core/src/release/auth/mod.rs`

- `Cli` gains `no_browser`, the variables its flow is run with where no browser is to open; github's is `GH_BROWSER=echo`.

## CHANGE: `mock/crates/homma-core/src/release/auth/flow.rs`

- `Prompt::hand_over` takes the variables to run the command with beside the command, FROM the command alone.
- `fix` hands a cli's flow the entry's `no_browser` under the flag and none without it, FROM dropping the flag there. What it says it runs names them.

## CHANGE: `mock/crates/homma-engine/src/cmd/release/auth.rs`

- `Terminal::hand_over` runs the command with those variables set.

## CHANGE: `mock/crates/homma-core/src/release/auth/tests/fix.rs`

- `Pasting` takes the second argument.
- NEW `a_cli_s_flow_is_told_to_open_no_browser_only_where_the_flag_is_given`.

## CREATE: `mock/crates/homma-engine/tests/cli_release_auth.rs`

- NEW `the_no_browser_of_fix_and_of_the_group_reaches_the_flow_of_gh`: a stand-in for `gh`, alone on the path, writes down the browser it was run with; `fix github` and the group with no verb, each with the flag and without.
