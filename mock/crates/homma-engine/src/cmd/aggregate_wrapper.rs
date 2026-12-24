//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The wrapper homma writes in front of a member's hook: the scope check that
//! decides whether a call lands in the hook's repository, shared by every
//! wrapper homma writes. How a registration names its hook is `homma-org`'s
//! read of a member's registrations.

/// The one program every registration of a hook runs it with, or the problem
/// to report for `shown` where there is not one.
///
/// Two registrations running one hook two ways cannot share a wrapper, since it
/// runs the hook one way. A runner that is a line of shell rather than a
/// program is refused too: the wrapper puts it in front of the hook in an
/// `exec`, which runs a program with arguments, so an assignment in front of
/// the hook fails there and a separator before it runs something else. `cd dir
/// && .claude/hooks/x.sh` would `exec` a `cd` binary, which exits 0, and that
/// would read as the hook's approval.
pub(crate) fn one_runner<'a>(
    runners: impl Iterator<Item = &'a str>,
    shown: &str,
) -> Result<String, String> {
    let runners: std::collections::BTreeSet<&str> = runners.collect();
    if runners.len() > 1 {
        let ways: Vec<String> = runners
            .iter()
            .map(|r| if r.is_empty() { "itself".to_string() } else { format!("`{r}`") })
            .collect();
        return Err(format!(
            "`{shown}` is run through {} by different registrations, and one wrapper can \
             only run it one way; not carried",
            ways.join(" and ")
        ));
    }
    let runner = runners.first().copied().unwrap_or("");
    let assignment = runner
        .split_whitespace()
        .next()
        .is_some_and(|w| w.contains('='));
    let shell = ['&', ';', '|', '(', ')', '`', '<', '>'];
    if assignment || runner.contains(shell) || runner.contains("$(") {
        return Err(format!(
            "`{shown}` is run through `{runner}`, which is a line of shell rather than a \
             program, and the wrapper can only run a program with arguments; not carried"
        ));
    }
    Ok(runner.to_string())
}

/// Escape a string for embedding inside a bash single-quoted literal.
/// Replaces each `'` with `'\''` so the generated script is safe for
/// paths or names that happen to contain a single quote.
pub(crate) fn sh_single_quote_escape(s: &str) -> String {
    s.replace('\'', "'\\''")
}

/// The lines by which bash has its own `builtin` back, and `$unowned` where it cannot have it.
///
/// A startup file may name a function `builtin`, which goes before the builtin, and so may it one
/// `unset`. In the POSIX mode `unset` is found before a function, and an assignment, which nothing goes
/// before, turns that mode on. All that is done in it is one line, so none of it is read under the aliases
/// the mode reads, and a `\` keeps a word from one the file turned on. The mode is left where it was off,
/// with the one option it leaves on, by which a substitution takes over `set -e`.
///
/// Whether the word then works is asked of it on a line of its own: a function marked read-only stays, and
/// an assignment to a name the file locked drops the rest of the line it is on. A function `enable` is taken
/// away too, and only where that is known is the word turned on by that name, for a file that turned it off.
macro_rules! own_builtin {
    ($unowned:literal) => {
        concat!(
            r#"homma_own= homma_opts=:${BASHOPTS-}:; case :$SHELLOPTS: in *:posix:*) \unset -f builtin enable && homma_own=0 ;; *) POSIXLY_CORRECT=1; \unset -f builtin enable && homma_own=0; \unset POSIXLY_CORRECT ;; esac >/dev/null 2>&1
"#,
            r#"\builtin eval homma_own=1 >/dev/null 2>&1; case $homma_own in 0) \enable builtin >/dev/null 2>&1; \builtin eval homma_own=1 >/dev/null 2>&1 ;; esac
"#,
            r#"case $homma_own in 1) ;; *) "#,
            $unowned,
            r#" ;; esac; case $homma_opts in *:inherit_errexit:*) ;; *) \builtin shopt -u inherit_errexit 2>/dev/null ;; esac
"#
        )
    };
}

/// The first lines of every script homma writes for the host, the first of which any shell reads: one run by
/// another shell than bash hands itself to bash, since that shell ends with 2 at the first line it
/// cannot read, and 2 says that the hook refused.
///
/// The `bash` of the `PATH` is asked first whether it is one, and the shell that was asked reads the
/// script itself: one started by its name, or by the path bash gives for itself, is found by a second
/// search, which may find another. Where it is another shell under that name nothing can read the
/// script, so it is not started, which would start it again without end, and `$otherwise` is what is
/// done instead. A name that is not absolute is read from the working directory, where the shell that
/// began the script found it, since `.` looks one with no slash up on the `PATH` first. It is read by
/// the builtin named outright, since a startup file may name a function `.`, which goes before it, and
/// the script would then end with 0 and nothing judged. The lines after the first are [`own_builtin`]'s, which
/// go before that read too.
macro_rules! in_bash {
    ($otherwise:literal, $unowned:literal) => {
        concat!(
            r#"[ -n "${BASH_VERSION:-}" ] || exec bash -c '[ -n "${BASH_VERSION:-}" ] || { "#,
            $otherwise,
            r#"; }; "#,
            own_builtin!($unowned),
            r#"case $0 in /*) \builtin . "$0" ;; *) \builtin . "./$0" ;; esac' "$0" "$@"
"#,
            own_builtin!($unowned)
        )
    };
}

/// The first lines of a guard, a row's script, a member's wrapper and the gate: with no bash to run
/// it, it says so and refuses, since a call it did not judge is not one it let by.
pub(crate) const IN_BASH_SH: &str = in_bash!(
    r#"echo "homma: the \`bash\` on the PATH is another shell, so this hook cannot run and refuses" >&2; exit 2"#,
    r#"echo "homma: a startup file keeps \`builtin\` from this shell, so this hook cannot run and refuses" >&2; exit 2"#
);

/// The first lines of the notices' script, which decides nothing where it cannot run.
pub(crate) const NOTICES_IN_BASH_SH: &str = in_bash!("exit 0", "exit 0");

/// Where a wrapper sits, put into `$HERE` by the shell alone: a program that names a directory and
/// fails names none, and two directories up from none is the root of the disk.
pub(crate) const HERE_SH: &str = r#"HERE=${BASH_SOURCE[0]}
case "$HERE" in
    */*) HERE=${HERE%/*} ;;
    *)   HERE=. ;;
esac
"#;

/// The scope check every wrapper carries, as bash reading the host's JSON from
/// `$INPUT`. It defines `lands_in <dir>`, true when the call lands anywhere
/// under that directory: a file tool on its file, a shell call in its directory
/// and on every path its command names, read relative to that directory. Where
/// the host names no directory, the wrapper's own stands in, which is the
/// workspace root whatever the session did.
///
/// A command is split on everything that cannot be part of a path, which takes
/// quotes, separators, redirections and the `=` of `--flag=path` apart. A file
/// or a piece climbing with `..` lands everywhere, and a directory's absolute path anywhere
/// in the command counts, which is what catches one with a space in it. A call
/// that does not read lands everywhere too: one that is not one table, one that
/// holds something other than a text in a field read here, or one that has
/// `tool_calls`, `file_path` or `worktree_path` beside its input.
///
/// Not seen: a relative path with a space in it, a path spelled through a
/// variable, a glob, a brace, or a quote or a backslash inside it, a directory
/// above the repository named whole, a path or a session's directory that
/// reaches it through a link, a place in any other field, and what a script the
/// command runs does next.
pub(crate) const LANDS_IN_SH: &str = r#"# A call that does not read says nothing of where it lands, so it lands everywhere: one that is no
# one table, one with a field that is no text, one that names its place under `tool_calls`,
# `file_path` or `worktree_path` beside its input, and one a program below fails on, the first of a
# pipe as well as the last. A place in any other field is not seen.
set -o pipefail
UNREAD=
FILE=$(printf '%s' "$INPUT" | jq -rs 'def text: if . == null or type == "string" then . else error("no text") end;
    if length == 1 and (.[0] | type) == "object" then .[0] else error("no one table") end
    | if has("tool_calls") or has("file_path") or has("worktree_path") then error("a place not read") else . end
    | [.cwd, (.tool_input | .file_path, .path, .notebook_path, .cwd, .command)] | map(text)
    | .[1] // .[2] // .[3] // empty' 2>/dev/null) || UNREAD=1
CWD=$(printf '%s' "$INPUT" | jq -r '.cwd // .tool_input.cwd // empty' 2>/dev/null) || UNREAD=1
CMD=$(printf '%s' "$INPUT" | jq -r '.tool_input.command // empty' 2>/dev/null) || UNREAD=1
[ -n "$CWD" ] || CWD=$PWD

under() {
    case "$2" in
        "$1"|"$1"/*) return 0 ;;
    esac
    return 1
}

# Puts the path `$1` into `P` with each `.` component and each doubled `/` taken out, so a place
# spelled another way is the same place. Most hold neither, and a command may have very many.
fold() {
    P=$1
    case "$P" in
        *//*|*/./*|*/.) ;;
        *) return 0 ;;
    esac
    while [ "${P//\/.\//\/}" != "$P" ]; do
        P=${P//\/.\//\/}
    done
    while [ "${P//\/\//\/}" != "$P" ]; do
        P=${P//\/\//\/}
    done
    P=${P%/.}
}
fold "$CWD"
CWD=$P

# A path or piece climbing with `..` lands everywhere, since a guard skipped
# costs what the guard is for. Running one too often is not free either: a
# guard that denies can deny a call that never touched its repository.
lands_in() {
    local root=$1 base climbs first w words
    [ -z "$UNREAD" ] || return 0
    if [ -n "$FILE" ]; then
        case "$FILE" in
            ..|../*|*/..|*/../*) return 0 ;;
        esac
        case "$FILE" in
            /*) fold "$FILE" ;;
            *)  fold "$CWD/$FILE" ;;
        esac
        under "$root" "$P"
        return
    fi
    under "$root" "$CWD" && return 0
    [ -n "$CMD" ] || return 1
    # The directory's own absolute path, ended by anything a name cannot carry
    # on with, so a neighbour whose name only starts the same is not it.
    case "$CMD" in
        *"$root"|*"$root"[!A-Za-z0-9_.@%+,:~-]*) return 0 ;;
    esac
    words=$(printf '%s' "$CMD" | tr -c 'A-Za-z0-9_./~@%+,:-' ' ' 2>/dev/null) || return 0
    local IFS=$' \t\n'
    # The first part of the way from the directory to this one, which a relative word has to begin with
    # where it does not climb, and none where there is none, since no relative word begins with a slash.
    # Every one climbs where the directory does.
    base=${CWD%/}
    first=/
    climbs=
    case "$root" in
        "$base"/*) first=${root#"$base"/}; first=${first%%/*} ;;
    esac
    case "$CWD/" in
        */../*) climbs=1 ;;
    esac
    set -f
    for w in $words; do
        # Most words are none of these, and a command may have very many.
        case "$w" in
            /*|'~/'*|.*|*..*|"$first"|"$first"/*) ;;
            *) [ -n "$climbs" ] || continue ;;
        esac
        case "$w" in
            '~/'*) w=${HOME:-}/${w#'~/'} ;;
            /*) ;;
            *) w=$CWD/$w ;;
        esac
        fold "$w"
        w=$P
        case "$w" in
            */..|*/../*) set +f; return 0 ;;
        esac
        if under "$root" "$w"; then
            set +f
            return 0
        fi
    done
    set +f
    return 1
}
"#;

/// Build the wrapper script body for an aggregated hook.
///
/// Both paths are relative, and that is the whole of this function.
/// `repo_rel_path` is the repo's path under the workspace, which the manifest
/// already holds for the detected member; `hook_rel_path` is the hook's
/// path under the repo. Neither names a machine. `runner` is the program the
/// registrations run the hook with, as they wrote it, and empty where the host
/// runs the file itself.
///
/// A wrapper sits at `<workspace>/.claude/hooks/<file>`, a fixed depth, so it
/// finds the workspace from its own location and needs no baked prefix and no
/// environment variable. That is what keeps a wrapper working after its clone
/// is moved or renamed.
///
/// The emitted wrapper:
/// 1. Locates the workspace from its own path and derives the repo root and the
///    real hook under it.
/// 2. Exits 0 when there is no hook there to run: not executable, or with a
///    runner, not a file. That is the case where this workspace has not cloned
///    the repo, and it declines rather than reporting an approval it did not
///    make.
/// 3. Hands off without narrowing when `jq` is missing, since it cannot read
///    where the call lands.
/// 4. Exits 0 when the call does not land under the repo root, by
///    [`LANDS_IN_SH`].
/// 5. Otherwise replaces itself with the real hook, passing on its own
///    arguments and re-feeding the original stdin, in the directory the host
///    ran it in. A relative path in the payload is relative to that directory,
///    so running the hook anywhere else would have it misread one.
pub(crate) fn wrapper_script(
    repo_name: &str,
    repo_rel_path: &str,
    hook_rel_path: &str,
    runner: &str,
) -> String {
    let repo_rel = sh_single_quote_escape(repo_rel_path);
    let hook_rel = sh_single_quote_escape(hook_rel_path);
    let present = if runner.is_empty() { "-x" } else { "-f" };
    let run = if runner.is_empty() { String::new() } else { format!("{runner} ") };
    let lands_in = LANDS_IN_SH;
    format!(
        r##"#!/usr/bin/env bash
# Aggregated from `{repo_name}` by `homma agent regen`.
# Scoped to {repo_rel_path}, relative to the workspace this file sits in.
# Source hook: {repo_rel_path}/{hook_rel_path}

{IN_BASH_SH}set -u

{HERE_SH}WS=$(\builtin cd -- "$HERE/../.." >/dev/null && pwd) || exit 0
REPO_REL='{repo_rel}'
case "$REPO_REL" in
    /*) REPO_ROOT="$REPO_REL" ;;
    *)  REPO_ROOT="$WS/$REPO_REL" ;;
esac
ORIG_HOOK="$REPO_ROOT"'/{hook_rel}'

# Not cloned in this workspace: there is no guard here to run, and declining is
# the honest answer rather than an approval nobody made.
[ {present} "$ORIG_HOOK" ] || exit 0

# The one layer a hook's notice passes through, where this workspace has it: a line already
# said in this session within the TTL is left out. It never touches a block or a deny.
DEDUP=()
[ -x "$WS/tools/hookdedup/hookdedup" ] && DEDUP=("$WS/tools/hookdedup/hookdedup" run)

INPUT=$(cat)

# Without `jq` this cannot read where the call lands, so it cannot narrow to
# this repo. It forwards instead of guessing: forwarding is what happens with no
# aggregation at all, so the guard runs more often than it needs to and never
# silently fails to run.
if ! command -v jq >/dev/null 2>&1; then
    \builtin exec ${{DEDUP[@]+"${{DEDUP[@]}}"}} {run}"$ORIG_HOOK" "$@" <<<"$INPUT"
fi

{lands_in}
lands_in "$REPO_ROOT" || exit 0

\builtin exec ${{DEDUP[@]+"${{DEDUP[@]}}"}} {run}"$ORIG_HOOK" "$@" <<<"$INPUT"
"##
    )
}

#[cfg(test)]
#[path = "aggregate_wrapper_tests.rs"]
pub(in crate::cmd) mod tests;

#[cfg(test)]
#[path = "aggregate_wrapper_handoff_tests.rs"]
mod handoff_tests;
