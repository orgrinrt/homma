# The index pin and the installed index format

Date 2026-11-29. Branch `work/homma-reads-the-current-index`.

## Facts

- homma's `dev` (6b70254) locks the index crate at ef97f1b in `mock/Cargo.lock`. ef97f1b is on the crate's `dev`, committed 2026-11-26; its `CHUNKER_VERSION` is 2.
- The index crate's `dev` is 01ae969 (2026-11-28 13:01), `CHUNKER_VERSION` 6, set on 2026-11-27 00:54 on a branch that then landed on that `dev`.
- The pin was last moved on 2026-11-26 19:23, to the crate's `dev` tip of that minute. Nothing moved it after the crate's `dev` went to chunker 6.
- The installed `homma` is the launcher, installed with `cargo install --locked --path launcher`. The launcher builds the engine on first use with `cargo install --locked --git <forge> --rev <the commit the branch dev resolved to>`; the engine's install record names `rev=6b70254`. So the engine reads the lock of that commit: index crate ef97f1b, chunker 2.
- The index tool that writes the indexes is a launcher too. It builds its engine from the trunk of the index crate's repository, resolved to 01ae969, chunker 6, and that engine writes every index.
- Both binaries follow `dev` of their own repository, but homma's `dev` carries a lock that names the index crate by commit, and `--locked` makes that commit the one built. The two came apart the moment the crate's `dev` moved its chunker past the commit homma's lock names, which nothing in homma's tree can notice.

## The fault shown

The installed `homma`, asked from a root with six built indexes: every built index is "not asked", each with `the index header's chunker is 6 and the caller brought 2`, the headline `nothing in any index answers`, exit 1.

## The fix on the branch

- `mock/Cargo.lock`: the index crate's source line moves ef97f1b to 01ae969. Only that line; its dependency set is unchanged. (`cargo update -p` also moved `windows-sys` for five packages, which is not wanted and was not taken.)
- The one test that stated the format as a number, chunker 2, failed at the new pin, the only failure of the 48 search tests; it states 6 now.
- A search in which no index could be asked opens `no index could be asked <question>; each is named below with why`, where it said `nothing in any index answers`, which reads as an answer. The exit status was already a reported failure. Test `a_search_whose_every_index_is_refused_for_its_format_does_not_say_nothing_answers` failed first on the old headline; its control, an index of the crate's own chunker asked for a word it lacks, still says `nothing in any index answers`.
- Design round 202611290944-j6g2 carries the topic and the two changelists; `mock/DESIGN.md.tmpl` and `docs/DESIGN.md` say the headline.

Tests: `cargo mock test -p homma-engine` green (1074 tests). `cargo mock --lint-only --commit` green, with six file-size warnings that existed before; `cmd/search/mod.rs` grew by nine lines and is in the open ticket on its size.

## Proof

The engine was built from the branch (`cargo build --locked -p homma-engine`) and run from a root holding six indexes written by the index tool, against the same question the installed `homma` was asked.

- The index tool, asked the question, returned hits.
- The installed `homma` (engine locked at ef97f1b) opened `nothing in any index answers` and listed the built indexes it asked, each as not asked because the header's chunker is `6` and the caller brought `2`. Exit 1.
- The branch build returned hits from the indexes and listed all six under `INDEXES`: five answered, asked by words; the sixth was not asked because its cache is not built.

Every built index answers on the branch build; the one not asked is not built. Exit codes of `search --limit 1 <word>`: installed 1, branch build 0.

## The class

A lock pins the crate by commit and the crate's trunk moves without homma's tree changing, so no check inside homma's tree can see the pair come apart: the only place that knows both numbers is where the two binaries are installed side by side. A lint or tool in homma that read the crate's trunk would make every commit's gate depend on another repository and the network, and fail whenever the trunk moves; a test stating the number moves only when someone moves it. The check belongs to the installation that puts the pair side by side: after the indexes are built, one `homma search --limit 1 <word>` from the root, which exits non-zero exactly when no index answered, and fail that step with its first lines. Where the installation cannot run it, the headline change here is what the first person to ask sees.

A structural alternative for that installation: build the index tool's engine at the commit homma's lock names, so the writer cannot be newer than the reader; it trades the divergence for an older writer and needs the tool's launcher to take a revision.

## What lands a fixed homma in a new environment

The engine is built from the forge at the commit homma's `dev` resolves to (the launcher re-resolves the branch hourly), `--locked`. Landing this branch on `dev` is enough for an environment started after the resolution refreshes; no release candidate is involved. An environment already up keeps its built engine and its branch resolution until they are dropped from the launcher's cache.

The pin falls behind again at the next chunker bump of the index crate until the probe is in the installation; whoever bumps the crate's chunker bumps homma's lock the same day.
