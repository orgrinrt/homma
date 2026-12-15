# Sketch findings: under the host's documented matching, a deny line of a command's leading words matches no word inside a message, a line with a wildcard before a word does, and the lines an option gives need three positions

**Date:** 2026-12-09
**Outcome:** WORKS
**Unblocks:** the three forms of a denial and what each costs: the single line of leading words `<tool>(<words> *)`; the three lines an option gives, first, later and last; a line kept as written. Also the verb's matcher taking off the wrappers and leading assignments the documentation names before a deny line is matched.

## Hypothesis

The host's permission documentation says:
- a shell rule matches the whole command text, `*` standing for any text, spaces included;
- a rule with no `*` matches one exact command;
- a trailing ` *` that is the rule's only wildcard also matches the bare command;
- before a deny rule is matched, the host takes off any leading assignment and the wrappers it names.

If so:
- A line with a wildcard before a word matches that word inside a commit message where it follows a space.
- A line of leading words matches only a command that begins with them, and also matches it behind a wrapper or an assignment.
- An option right after the leading words is not matched by a line with a wildcard before the option, so an option needs a line for each position.
- An option written in quotes is matched by no option line, because the host matches the text as written.

Settled by writing the documented matching as a glob over text with that stripping, and running it over the cases. The stripping is run on and off, and a matcher over shell words is run with its quote handling broken.

## What was tried, in order

`src/main.rs`, no dependencies, built and run from this directory under the repository's toolchain (`rustc 1.98.0-nightly (57d06900f 2026-05-27)`).

1. The first message tried, `git commit -m "restore the file the last commit removed"`, gave `false` under `git * restore*`. The word follows the opening quote, and the pattern needs a space before it. The message was changed so the word follows a space inside the quotes.

2. `cargo run -q`, whole:

```
== a line as written, the stripping on
git restore                                ["git restore *"]
timeout 30 git restore src/lib.rs          ["git restore *"]
FOO=1 git restore src/lib.rs               ["git restore *"]
git commit -m x --no-verify                ["git commit * --no-verify*"]
git commit "--no-verify" -m x              []
git commit --no-verify -m x                []
git commit -m "say --no-verify here"       ["git commit * --no-verify*"]
git -c core.hooksPath=/x commit -m x       ["*hooksPath*"]
== the option lines ["git commit --no-verify *", "git commit * --no-verify *", "git commit * --no-verify"]
git commit --no-verify                     true
git commit --no-verify -m x                true
git commit -m x --no-verify                true
git commit -m x --no-verify -q             true
git commit "--no-verify" -m x              false
git commit -m "say --no-verify here"       true
git commit -m x --no-verify-not            false
git commit -m x                            false
== the host's documented matching
git * restore*   git commit -m "fix: restore the file the last commit removed" true
git * restore*   git restore src/lib.rs                                     false
git restore      git commit -m "fix: restore the file the last commit removed" false
git restore      git restore src/lib.rs                                     false
git restore *    git commit -m "fix: restore the file the last commit removed" false
git restore *    git restore src/lib.rs                                     true
lines of [git, restore]: ["git restore", "git restore *"]
a line of [git, restore] matches the message: false
git commit * --no-verify *   git commit -m "never pass --no-verify here" -q   true
== the words matcher, broken = false
git commit --no-verify -m x              true
git commit -m "--no-verify"              false
git commit -m "fix: say --no-verify"     false
git status                               false
```

3. Shown able to fail, the stripping: `cargo run -q -- --no-strip` matches with nothing taken off, and the wrapper and assignment cases go unmatched:

```
== a line as written, the stripping off
git restore                                ["git restore *"]
timeout 30 git restore src/lib.rs          []
FOO=1 git restore src/lib.rs               []
```

4. Shown able to fail, the words matcher: `cargo run -q -- --break` strips the quotes before an option is compared, and the quoted option is refused:

```
== the words matcher, broken = true
git commit --no-verify -m x              true
git commit -m "--no-verify"              true
git commit -m "fix: say --no-verify"     false
git status                               false
```

## The result

Under the documented matching:
- `git * restore*` matches `restore` inside a message after a space.
- `git restore *` matches `git restore` bare and `git restore src/lib.rs`, does not match the message, and matches the command behind `timeout 30` and behind `FOO=1` once they are taken off.
- A line kept as written, `*hooksPath*`, matches the word anywhere in the text.
- `git commit * --no-verify*` misses the option right after the words (`git commit --no-verify -m x`).
- The three option lines match the option bare, first, later and last. They also match a quoted message holding the option after a space, and they do not match `--no-verify-not` or the option written in quotes.

The words matcher from the first form of this sketch passes a quoted option. It is no longer what the design rests on: the verb now matches the host's lines as the documentation states the host does.

## What is NOT established

- That the host matches as its documentation says. No session of the host was run: a hosted session refusing a call under each line would observe it.
- That a hook exiting 2 blocks a call before the permission rules, and that exit 1 lets the call go on. Documented, not observed.
- The host's splitting of compound and nested commands, and how it takes the arguments of each wrapper. Here only `timeout` and its duration are modelled, and every case is one command.
- A program's option before the leading words (`git -C . restore`), a path to the program, and the command run through another shell. None is matched here, as the documentation says of its own lines.

