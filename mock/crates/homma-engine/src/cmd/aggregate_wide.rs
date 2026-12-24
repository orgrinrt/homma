//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! Where a call lands beside what [`super::LANDS_IN_SH`] reads, for the wrapper of a row whose failure
//! refuses the call.

/// Bash that defines `may_land_in <dir>`, true where a call may reach that directory by a way
/// `lands_in` does not see, whose names it uses and after which it is asked.
///
/// A row that says a call is refused where its hook fails is not to be passed over in silence, so a
/// place that may be the directory is taken for it: a directory above it, a word with a glob whose
/// parts match the parts of its path as far as the shorter of the two goes, a brace read as a `*`, a
/// word the shell joins from what quotes and backslashes part, and the session's directory and a
/// file's with their links resolved. A program that fails here says that the call may land.
///
/// No directory is read for a glob, which would walk the disk for `/*/*/*`. Not seen: a relative path
/// with a blank in it, a path through a variable, a word of a command through a link, a command that
/// works on its own directory and names none, and what a script goes on to do.
pub(crate) const MAY_LAND_IN_SH: &str = r#"# The row refuses a call its hook could not judge, so a place that may be its repository's is taken
# for its own. A program that fails here leaves the call to the hook.

# Puts the path `$1` into `P` with its links resolved, as far as it is there.
resolved() {
    local at=$1 rest= hops=0 to
    while :; do
        if [ -d "$at" ]; then
            P=$(cd -P -- "$at" 2>/dev/null && pwd -P) || return 1
            P=${P%/}$rest
            return 0
        fi
        if [ -L "$at" ]; then
            # A link that leads round leads nowhere, so it is a place like any other.
            [ "$hops" -lt 40 ] || { P=$1; return 0; }
            hops=$((hops + 1))
            to=$(readlink -- "$at" 2>/dev/null) || return 1
            case "$to" in
                /*) at=$to ;;
                *)  at=${at%/*}/$to ;;
            esac
            continue
        fi
        case "$at" in
            */*) ;;
            *) P=$1; return 0 ;;
        esac
        rest=/${at##*/}$rest
        at=${at%/*}
        [ -n "$at" ] || at=/
    done
}

# Whether the path `$2`, each part of it a pattern, is `$1`, below it or above it.
matches() {
    local r=${1#/}/ w=${2#/}/
    while [ -n "$r" ] && [ -n "$w" ] && [ "$w" != / ]; do
        case "${r%%/*}" in
            ${w%%/*}) ;;
            *) return 1 ;;
        esac
        r=${r#*/}
        w=${w#*/}
    done
    return 0
}

may_land_in() {
    local root=$1 real below first text joined words w brace
    resolved "$root" || return 0
    real=$P
    if [ -n "$FILE" ]; then
        case "$FILE" in
            /*) resolved "$FILE" || return 0 ;;
            *)  resolved "$CWD/$FILE" || return 0 ;;
        esac
        under "$real" "$P"
        return
    fi
    resolved "$CWD" || return 0
    under "$real" "$P" && return 0
    [ -n "$CMD" ] || return 1
    # What a relative word has to match and the first part of that, none where the session is in no
    # directory above this one, and no relative word begins with a slash.
    below=
    case "$real" in
        "${P%/}"/*) below=${real#"${P%/}"/} ;;
    esac
    first=${below%%/*}
    first=${first:-/}
    text=$CMD
    brace='\{[^][:space:]{}"'\'']*(,|\.\.)[^][:space:]{}"'\'']*\}'
    while [[ $text =~ $brace ]]; do
        text=${text//"${BASH_REMATCH[0]}"/*}
    done
    joined=$(printf '%s' "${text//$'\\\n'/}" | tr -d "\"'\\\\" 2>/dev/null) || return 0
    local IFS=$' \t\n'
    for text in "$text" "$joined"; do
        case "$text" in
            *"$root"|*"$root"[!A-Za-z0-9_.@%+,:~-]*) return 0 ;;
        esac
        words=$(printf '%s' "$text" | tr -c 'A-Za-z0-9_./~@%+,:*?[]!^-' ' ' 2>/dev/null) || return 0
        set -f
        for w in $words; do
            case "$w" in
                '~'|'~/'*) w=${HOME:-}${w#'~'} ;;
                /*) ;;
                *)
                    # Most words are none of these, and a command may have very many.
                    case "$w" in
                        "$first"|"$first"/*|.*|*..*|*[*?[]*) ;;
                        *) continue ;;
                    esac
                    fold "/$w"
                    case "$P/" in
                        */../*) set +f; return 0 ;;
                    esac
                    if [ -n "$below" ] && matches "$below" "$P"; then
                        set +f
                        return 0
                    fi
                    continue
                    ;;
            esac
            fold "$w"
            case "$P/" in
                */../*) set +f; return 0 ;;
            esac
            if matches "$root" "$P" || matches "$real" "$P"; then
                set +f
                return 0
            fi
        done
        set +f
    done
    return 1
}
"#;
