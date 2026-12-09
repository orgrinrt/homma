# Sketch findings: a deny line made from a command's leading words matches no word inside a commit message, under the host's documented matching

**Date:** 2026-12-09
**Outcome:** WORKS
**Unblocks:** the design's denial by leading words, its two host lines `<tool>(<words>)` and `<tool>(<words> *)`, and the refusal's matcher over shell words that keeps a quoted word whole; a denial with options is held by the matcher alone.

## Hypothesis

The host's permission documentation says a shell rule matches the whole command text, with `*` standing for any text, spaces included, and that a rule with no `*` matches one exact command. If so, a deny line with a wildcard before a word (`git * restore*`) matches a commit whose message holds that word after a space, and the two lines made from a command's leading words (`git restore`, `git restore *`) match only a command beginning with them. A line saying that an option stands anywhere after the subcommand needs a wildcard before the option, and so can match the option inside a message. A matcher over shell words that keeps a quoted word whole, quotes and all, refuses the option as a word of its own and passes the same word quoted. Settled by writing the documented matching as a glob over text, and the words matcher, and running both over the cases.

## What was tried, in order

`src/main.rs`, no dependencies, built and run with `cargo run -q` from this directory under the repository's toolchain (`rustc 1.98.0-nightly (57d06900f 2026-05-27)`).

1. The first run used the message `git commit -m "restore the file the last commit removed"`. Here `git * restore*` gave `false`, because the word follows the opening quote and the pattern needs a space before it. The case is real, but it is not the one the hypothesis names. The message was changed to `git commit -m "fix: restore the file the last commit removed"`, where the word follows a space inside the quotes.

2. The run, whole:

```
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

3. Shown able to fail: `cargo run -q -- --break` strips the quotes from a word before it is compared with an option. The quoted option is then refused:

```
== the words matcher, broken = true
git commit --no-verify -m x              true
git commit -m "--no-verify"              true
git commit -m "fix: say --no-verify"     false
git status                               false
```

## The result

Under the documented matching:
- a deny line with a wildcard before a word matches that word inside a commit message;
- neither of the two lines made from the leading words `git restore` matches that message, and `git restore *` matches `git restore src/lib.rs`;
- a line placing an option after a wildcard (`git commit * --no-verify *`) matches a message that holds the option followed by a space.

The words matcher refuses `--no-verify` standing as a word of its own and passes it quoted, alone or inside a sentence. It refuses the quoted form once the quotes are stripped.

## What is NOT established

- That the host matches as its documentation says. No session of the host was run: a hosted session refusing a call under each line would observe it.
- That a hook exiting 2 before a call blocks it ahead of the permission rules, and that the session reads the hook's line. Documented, not observed.
- The host's splitting of compound commands and its stripping of wrappers and leading assignments. Not modelled here; every case is one command with no wrapper.
- A program option before the leading words (`git -C . restore`). It matches neither the lines nor the matcher, as the documentation says of its own lines.
