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
/// parts match the parts of its path as far as the shorter of the two goes, a brace read as a `*`, or
/// as a `**` where a `/` is in it, a word the shell joins from what quotes and backslashes part, one
/// written onto an option or beside a `:`, a `,` or an `@`, and the session's directory and a file's
/// with their links resolved. A program that fails here says that the call may land.
///
/// No directory is read for a glob, which would walk the disk for `/*/*/*`. Not seen: a path through a
/// variable, a word of a command through a link, a relative one after the command changed its
/// directory by a word that says nothing of the workspace, a command that works on its own directory
/// and names none, and what a script goes on to do.
pub(crate) const MAY_LAND_IN_SH: &str = r#"# The row refuses a call its hook could not judge, so a place that may be its repository's is taken
# for its own. A program that fails here leaves the call to the hook.

# Puts the path `$1` into `P` with its links resolved, as far as it is there.
resolved() {
    local at=$1 rest= hops=0 to
    while :; do
        if [ -d "$at" ]; then
            P=$(\builtin cd -P -- "$at" >/dev/null 2>&1 && pwd -P) || return 1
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

# Puts `$1` into `P` with each character that may part two words made one that does not.
plain() {
    P=${1//[!A-Za-z0-9_.\/-]/_}
}

# Writes each name of the paths `$@` into `T` as `plain` does, so no word is parted in one.
named() {
    local path rest name
    for path in "$@"; do
        rest=${path#/}/
        while [ -n "$rest" ]; do
            name=${rest%%/*}
            rest=${rest#*/}
            plain "$name"
            [ "$P" = "$name" ] || T=${T//"$name"/$P}
        done
    done
}

# Puts the way from the directory `$1` to `$2` into `P`, none where it is not below that.
way_to() {
    local base=${1%/}
    case "$2" in
        "$base"/*) plain "${2#"$base"/}" ;;
        *) P= ;;
    esac
}

# Whether the path `$2`, each part of it a pattern, is `$1`, below it or above it. A `**` goes on
# through any number of parts.
matches() {
    local r=${1#/}/ w=${2#/}/ part
    while [ -n "$r" ] && [ -n "$w" ] && [ "$w" != / ]; do
        part=${w%%/*}
        case "$part" in
            *'**'*)
                case "${r%%/*}" in
                    ${part%%'**'*}*) return 0 ;;
                esac
                return 1
                ;;
        esac
        case "${r%%/*}" in
            $part) ;;
            *) return 1 ;;
        esac
        r=${r#*/}
        w=${w#*/}
    done
    return 0
}

# Whether the word `$1` may reach what `may_land_in` is asked of, by the names it gave: the directory as it
# is written and as it is with its links resolved, the way to each, and the home.
may_reach() {
    local w=$1
    case "$w" in
        '~+'|'~+/'*) w=${w#'~+'}; w=${w#/} ;;
        '~'|'~/'*)   w=${w#'~'}; w=$home/${w#/} ;;
    esac
    case "$w" in
        /*) fold "$w" ;;
        *)  fold "/$w" ;;
    esac
    case "$P/" in
        */../*) return 0 ;;
    esac
    case "$w" in
        /*) matches "$written" "$P" || matches "$settled" "$P" ;;
        *)
            { [ -n "$way" ] && matches "$way" "$P"; } ||
                { [ -n "$settled_way" ] && matches "$settled_way" "$P"; }
            ;;
    esac
}

may_land_in() {
    local root=$1 real here written settled way settled_way home one two reading kept T words w
    resolved "$root" || return 0
    real=$P
    if [ -n "$FILE" ]; then
        case "$FILE" in
            /*) resolved "$FILE" || return 0 ;;
            *)  resolved "$CWD/$FILE" || return 0 ;;
        esac
        # A search names the directory it begins in, so one above lands as well.
        under "$real" "$P" || under "${P%/}" "$real"
        return
    fi
    resolved "$CWD" || return 0
    here=$P
    under "$real" "$here" && return 0
    [ -n "$CMD" ] || return 1
    way_to "$CWD" "$root"
    way=$P
    way_to "$here" "$real"
    settled_way=$P
    plain "$root"
    written=$P
    plain "$real"
    settled=$P
    plain "${HOME:-}"
    home=${P%/}
    # The first part of either way, and what no relative word begins with where there is none.
    one=${way%%/*} two=${settled_way%%/*}
    one=${one:-/} two=${two:-/}
    local IFS=$' \t\n'
    # Both as the shell joins what quotes and backslashes part.
    for reading in braces parts; do
        T=$CMD
        if [ "$reading" = braces ]; then
            # A brace a pattern, and one with a `/` in it any path from there. One with a quote in it is
            # most often no brace of the shell's, and is read by its items below.
            kept='A-Za-z0-9_./~@%+,:*?[]!^-'
            T=$(printf '%s\n' "$T" | LC_ALL=C sed -E -e ':a' \
                -e 's/\{([^][:space:]{}"'\'']*(,|\.\.)[^][:space:]{}"'\'']*(\/|\*\*)|[^][:space:]{}"'\'']*(\/|\*\*)[^][:space:]{}"'\'']*(,|\.\.))[^][:space:]{}"'\'']*\}/**/g' \
                -e 's/\{[^][:space:]{}"'\'']*(,|\.\.)[^][:space:]{}"'\'']*\}/*/g' \
                -e 'ta' 2>/dev/null) || return 0
        else
            # Each part that a mark sets off a word of its own.
            kept='A-Za-z0-9_./~+*?[]!^-'
        fi
        T=$(printf '%s' "${T//$'\\\n'/}" | tr -d "\"'\\\\" 2>/dev/null) || return 0
        named "$root" "$real" "${HOME:-}"
        words=$(printf '%s' "$T" | LC_ALL=C tr -c "$kept" ' ' 2>/dev/null) || return 0
        set -f
        for w in $words; do
            # Most words are none of these, and a command may have very many.
            case "$w" in
                -[A-Za-z]?*) w=${w#-?} ;;
                /*|'~'*|.*|*..*|*[*?[]*|"$one"|"$one"/*|"$two"|"$two"/*) ;;
                *) continue ;;
            esac
            if may_reach "$w"; then
                set +f
                return 0
            fi
        done
        set +f
    done
    return 1
}
"#;
