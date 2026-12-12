#!/usr/bin/env bash
# What a program run by a session's own call is given of the session, read by name and never by value.
#
#   probe.sh names <name>...          one line a name: `<name> set` or `<name> unset`
#   probe.sh same <name> <file>       whether the variable equals the first word of the file's first line,
#                                     printed as `equal` or `differs`, neither value printed
#
# Run from the shell tool of a session of the host, as one call. A name no program sets is passed among the
# names as the control that `unset` is printed at all.
set -u

case "${1:-}" in
    names)
        shift
        for n in "$@"; do
            if [ -n "${!n+x}" ]; then printf '%s set\n' "$n"; else printf '%s unset\n' "$n"; fi
        done ;;
    same)
        [ $# -eq 3 ] || { echo "usage: probe.sh same <name> <file>" >&2; exit 2; }
        [ -r "$3" ] || { echo "no file to compare with" >&2; exit 1; }
        read -r first _ < "$3"
        if [ "${!2-}" = "$first" ]; then echo equal; else echo differs; fi ;;
    *) echo "usage: probe.sh names <name>... | probe.sh same <name> <file>" >&2; exit 2 ;;
esac
