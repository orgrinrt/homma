# Review of the nudge upkeep branch, pass 2

Branch `work/homma-nudge-upkeep` at d9241ee against `dev`. The repository declares no canon, so `mock/DESIGN.md.tmpl` and `mock/crates/homma-api/DESIGN.md.tmpl` stand in for it. No suite was run in this pass; the bodies of the new tests in `agent_nudges_tests.rs`, `tests/wrappers.rs` and `tests/nudge_smoke.rs` were read, and each asserts something the code could get wrong.

## Verdict

No blockers.

## Pass 1

Findings 1, 2, 4, 6, 7, 9 and 11 are answered; 3 is settled outside this branch; 5 is answered by removing the unmeasured figure; 8 is answered in part (finding 1 below). `MATCHES` is the one configuration passed to both the compile and the parse, and the lock holds one `regex-syntax`. The state root goes through `renki-dirs`' `State`. The here-string's added newline changes nothing the engine reads: `serde_json::from_str` accepts trailing whitespace, and the programs get the parsed value.

## Findings

1. **should-fix**, `mock/crates/homma-engine/src/cmd/util.rs:335`. `contains("not a git repository")` also matches a `.git` file pointing at a missing directory (a removed worktree's checkout), which is a repository git cannot read, not no repository (`DESIGN.md.tmpl:1485`). Outside any repository git says `not a git repository (or any of the parent directories)`. Fix: match that longer form, which also covers the mount-point wording, and add a smoke test with a dangling gitfile.
2. **should-fix**, `cmd/tools/cache.rs:6-16`, `:59-63`, `record.rs:159-160`. The root resolution now serves two owners but lives in the tools module, whose own description is the directory a tool is fetched into, so the nudge record reaches into it for its state. Its marker names no ticket and sits on the test-only shim, not the copy. Fix: move the root resolution into a homma module of its own, keep `tools::cache::root()` as a caller, and put a ticketed marker on the copy, narrowed to the cache half.
3. **should-fix**, `cmd/tools/cache_tests.rs`. The precedence tests cover `Cache` only; for `State` only the `HOMMA_STATE` path is tested. Run the same cases over the `State` kind and drop the `Cache`-only shim.
4. **should-fix**, `wrapper.rs:104` and the design's paragraph on reading the payload. bash writes a here-string to a temporary file under `TMPDIR` (from 5.1 only past the pipe buffer, always on older bash), so an unwritable or full `TMPDIR` turns every call sent on into a hook error. Fix: hand the payload on through a pipe (`printf '%s' "$payload" | exec homma ...`), one fork on the sent-on path only, or state the dependency in the design.
5. **should-fix**, `mock/crates/homma-api/src/agent_nudges.rs` grew from 430 to 573 lines. Move the syntax configuration and the screen into `agent_nudges/screen.rs`.
6. **should-fix**, `mock/research/202611231815_report-hooks-lane-39.md`. Its title and file name name a roadmap step and a lane that are not in this repository. Retitle it after its subject and rename the file.
7. **nit**, `agent_nudges.rs:281-303`. The shared configuration sets no line terminator; both sides default to `\n` today. Add it so one change is a change to both.
8. **nit**, `mock/research/202611291900_review-of-the-nudge-upkeep/pass-1.md:13` refers to a person by role. Say "a decision outside this branch".
9. **nit**, `sources.md:127` names a shell tool that is not a dependency. Generalise it.

Nothing else in the notes, the review copy, the round files or the commit messages names anything outside the repository or quotes anyone.
