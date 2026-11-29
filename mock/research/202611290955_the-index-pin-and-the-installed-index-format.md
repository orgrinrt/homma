# The index pin and the installed index format

Date 2026-11-29. Branch `work/homma-reads-the-current-index`.

## Facts

- homma's `dev` (6b70254) locks the index crate at ef97f1b in `mock/Cargo.lock`. ef97f1b is on the crate's `dev`, committed 2026-11-26; its `CHUNKER_VERSION` is 2.
- The index crate's `origin/dev` is 01ae969 (2026-11-28 13:01), `CHUNKER_VERSION` 6, set in 657b4ff on 2026-11-27 00:54 on a work branch that then landed. Its other remote branches: `work/index-langs-4` 0b6d28e (2026-11-28 13:40, chunker 6), `mock/mock` 94c6ed1 (2026-11-28), `work/index-langs` f76d923 (2026-11-28), `work/index-code` 657b4ff (2026-11-27), `work/index-kept` d9255ff (2026-11-26), older work branches, and `main` 20acfe0 (September).
- The pin was last moved by 1bf6d36 (2026-11-26 19:23) to the trunk's tip of that minute. Nothing moved it after the trunk went to chunker 6.
- The installed `homma` is the launcher, installed with `cargo install --locked --path launcher`. The launcher builds the engine on first use with `cargo install --locked --git <forge> --rev <the commit the branch dev resolved to>`; the engine's install record names `rev=6b70254`. So the engine reads the lock of that commit: index crate ef97f1b, chunker 2.
- The installed index tool (`muisti`) is a launcher too. It builds its engine from the content repository's `muisti.toml`, `muisti_branch = "dev"`, resolved to 01ae969, chunker 6, and that engine writes every index.
- Both binaries follow `dev` of their own repository, but homma's `dev` carries a lock that names the index crate by commit, and `--locked` makes that commit the one built. The two came apart the moment the crate's trunk moved its chunker past the commit homma's lock names, which nothing in homma's tree can notice.

## The fault shown

Installed homma, asked from the content repository's root: every built index is "not asked", with `the index header's chunker is 6 and the caller brought 2`, the headline `nothing in any index answers`, exit 1.

## The fix on the branch

- `mock/Cargo.lock`: the index crate's source line moves ef97f1b to 01ae969. Only that line; its dependency set is unchanged. (`cargo update -p` also moved `windows-sys` for five packages, which is not wanted and was not taken.)
- The one test that stated the format as a number, chunker 2, failed at the new pin, the only failure of the 48 search tests; it states 6 now.
- A search in which no index could be asked opens `no index could be asked <question>; each is named below with why`, where it said `nothing in any index answers`, which reads as an answer. The exit status was already a reported failure. Test `a_search_whose_every_index_is_refused_for_its_format_does_not_say_nothing_answers` failed first on the old headline; its control, an index of the crate's own chunker asked for a word it lacks, still says `nothing in any index answers`.
- Design round 202611290944-j6g2 carries the topic and the two changelists; `mock/DESIGN.md.tmpl` and `docs/DESIGN.md` say the headline.

Tests: `cargo mock test -p homma-engine` green (1074 tests). `cargo mock --lint-only --commit` green, with six file-size warnings that existed before; `cmd/search/mod.rs` grew by nine lines and is in the open ticket on its size.

## Proof

Engine built from the branch (`cargo build --locked -p homma-engine`), run from the content repository's root against the indexes the index tool wrote:

```
$ muisti search "chunker version of the index"
.shared/scripts/life/tickets-muisti.toml:1223  0.0328
    key = "a_chunker_version_per_language_so_one_language_s_rule_change"
...
$ homma search "chunker version of the index"       (installed, engine locked at ef97f1b)
nothing in any index answers `chunker version of the index`
  clause-dev/.data/bench-runs  not asked, written 3 h ago
    the index header's chunker is `6` and the caller brought `2`
$ homma-engine search "chunker version of the index"   (branch build)
clause-dev   .shared/scripts/life/tickets-muisti.toml:1223 ...
clause-dev/.shared/research   retrieval-and-inference-over-a-private-corpus.md:641 ...
clause-dev/.data/op-responses 202611250954_fa460f1d_op-on-also-a-thing-i-want-done-on-this.md:15
INDEXES
  clause-dev/.data/bench-runs    2559 documents, asked by words
  clause-dev/.data/fetched       5590 documents, asked by words
  clause-dev/.data/op-responses  1722 documents, asked by words
  clause-dev/.data/voice/current not asked (its cache is not built)
  clause-dev/.shared/research    5157 documents, asked by words
  clause-dev                     4059 documents, asked by words
```

Every built index answers; the one not asked is not built. Exit codes of `search --limit 1 index`: installed 1, branch build 0.

## The class

A lock pins the crate by commit and the crate's trunk moves without homma's tree changing, so no check inside homma's tree can see the pair come apart: the only place that knows both numbers is where the two binaries are installed side by side. A lint or tool in homma that read the crate's trunk would make every commit's gate depend on another repository and the network, and fail whenever the trunk moves; a test stating the number moves only when someone moves it. The check belongs to the stand-up that installs the pair: after the indexes are built, one `homma search --limit 1 <word>` from the root, which exits non-zero exactly when no index answered, and fail the step with its first lines. Where the stand-up cannot run it, the headline change here is what the first person to ask sees.

A structural alternative for the stand-up: build the index tool's engine at the commit homma's lock names, so the writer cannot be newer than the reader; it trades the divergence for an older writer and needs the tool's launcher to take a revision.

## What lands a fixed homma in a new container

The engine is built from the forge at the commit homma's `dev` resolves to (the launcher re-resolves the branch hourly), `--locked`. Landing this branch on `dev` is enough for a container started after the resolution refreshes; no release candidate is involved. A container already up keeps its built engine and its branch resolution until they are dropped from the launcher's cache.

The pin falls behind again at the next chunker bump of the index crate until the probe is in the stand-up; whoever bumps the crate's chunker bumps homma's lock the same day.
