# The decisions the first canon rows stand on

Decided by the maintainer in answer to questions put to him while the unit, identity and messaging work around homma was planned. Each section holds the question and its options as they were put, and the decision. The options are the asker's words, shortened. The tenets under `mock/registry/tenet/` cite these sections in their `sources`.

The rows say what is homma's in homma's own terms.

## One name per unit

Question: how the messaging channels are cut. Options: one channel per arc; one per team plus one for all; one per arc plus an announcement channel.

Decision: one channel per body of work, and that body of work, its project, its state and its channel share one name, so everything of a unit is addressed by it. The channels are tied to actual projects and actual state files.

## What the concept is called

Question: what the one concept is called. Options: unit, with "project" for a path of one segment and "arc" for a deeper one, as words for depth only; project at every depth; arc at every depth.

Decision: the concept is a unit; project and arc say only how deep a unit sits.

## Whether units nest

Question: does a unit nest. Options: yes, a project and its arcs, `alpha` and `alpha::render`, one channel branch per project with the arcs inside it; no, every arc a flat name with its own branch; only projects are units, an arc staying a team addressed through its hand.

Decision: units nest by path, a project and its arcs being the same kind of thing at two depths, with one channel branch per project.

## Which states are kept

Question: which of the workspace's state files move under the unified names. Options: the live ones now; all of them; none renamed.

Decision: states can be deprecated to git history, where they stay archived. All states are audited, and only those that are not stale, deprecated, irrelevant or unimportant are kept. A project or an arc is then established for each, by the naming of the unified concept. The tree keeps the state of live units only.

## Dormant units

Question: what happens to three declared units whose state last moved two months earlier. Options: keep the row marked parked and archive the state; keep them as they are; archive the state and drop the row.

Decision: the three units are to be continued and are kept. A unit whose work is to be continued is live, however long it has slept.

## A handle the id grammar cannot spell

Question: how a handle is written inside an id when the path grammar cannot spell it, as with one that opens on a digit. Options: the catalogue row declares a path form beside the handle; the path standard admits an ident that opens on a digit; the handle changes.

Decision: what is named after a handle defaults to the handle. A check errors on the channel where the handle cannot be that name, and configuration may optionally set a different channel than the handle. The default needs no configuration and is overridden on errors or when wished.

## Where the identity catalogue lives

Question: where the catalogue of identities lives. Options: a catalogue file of its own beside the character files; the character files' front matter; the `[org.*]` rows of `homma.toml`.

Decision: the manifest, `homma.toml`, is the one source of truth. The identity catalogue is the manifest's identity rows and nothing else; a character file carries prose.

## One identity at a time

Question: what class of tree the workspace repository is. Options: an internal tree; a public-side tree; unchanged.

Decision: the workspace repository is private and keeps a track record going forward. The identities are the very ones the applets already allow importing. Each agent picks one identity from the catalogue, and one identity can only ever be used once at a time, so agents act as a single person who, doing one thing in one place, cannot be anywhere else. Identities carry human-like names and personalities, which are easier to make sense of than role names. A primary coordinator and the other coordinators have stable identities. Workers draw from the pool of those not in use or reserved for a role.

## A sticky container per identity

Raised without a question first, then put with these options: sticky per identity; fresh per job; sticky, capped.

Decision: sticky per identity. An identity keeps one container and one lane, and new work is assigned to it by whoever manages it, rather than each piece of work getting a container of its own.

## Teams

Question: what a lighter worker identity is. Options: journeymen, with sub-agents keeping the plus tag; a coordinator with a plus tag; eight journeymen.

Decision: journeymen. Teams are established: a hand reserves journeymen for its team for a week, and they are released after the weekly wrap-up. Through the week an identity works in one domain, which is less chaotic, and journeymen are considered juniors.

Also decided, without a question: other hands may be chosen for a team too, not only journeymen. Hands run on the larger models (opus or fable) and journeymen on the smaller ones (sonnet or haiku). Either kind can be either, with no static mapping.

## The memory of an identity

Raised without a question.

Decision: every identity keeps a memory of its own, synced and kept always, beside the memories split by position and those for all. Each identity starts with a spoofed past written to its personality.

## Where a channel lives

Question: where a channel lives. Options: a `sauna/<channel>` branch in the workspace repository; keep `coord/<channel>`; a repository of its own.

Decision: a channel is the branch `sauna/c/<channel>`.

## Git as the truth of the channels

Raised without a question, on the messaging tool.

Decision: the existing messaging tool is improved to use workers where they exist, to speed things up and manage the channels asynchronously, while git stays the source of truth. A worker can be shut down and things still work through git, slower or less nicely. A worker can be added and dropped at will, and everything syncs, stops and resumes seamlessly from and to the git state. A ping addresses a handle by default; names, nick or proper, are used in prose if at all, depending on personality. Attachments and reports no longer have a parallel place outside the repositories they concern, which had been a problem. They integrate with homma and, where one exists, with its mockspace, and reuse as much as they can from them: homma first, mockspace as an extra level of synergy.

## Addressing

Question: who may message whom. Options: anyone, but a message across teams does not wake; anyone, and every message wakes; feudal, through one's lead.

Decision: feudal, through one's lead, is the etiquette, and anyone may message anyone with every message waking its addressee as the de facto protocol. Breaking the etiquette is discouraged.

## Trust in the sender

Question: how far the sender of a message must be trusted. Options: advisory now, signed once a secrets store exists; advisory only; signed from the start.

Decision: signed from the start. Every message is signed by its identity's key from the first landing of the format.

## A parked identity

Question: what reaches an identity with no work this hour. Options: its hand's fire only; an hourly task for every identity; a six-hourly task while parked.

Decision: only a hand's fire reaches an identity, and only while it remains active and needed. After the third wake in a row with nothing to do, a hand parks and messages its lead, who wakes it by a ping when it is needed again.

## Hierarchical ids

Raised without a question.

Decision: a piece of work is queued to be done before other work starts: hierarchical ids or slugs for all tickets and similar rows, as the long runs of underscores are hard to read in prose. Ids are namespaced, for example `ticket::question::engine::internals::deps::allowed`. An id is a path, the schema kind first, then its namespaces, then a short leaf. A query by a prefix, such as `ticket::question::engine`, lists everything under it, and a query by an inner segment, such as `::internals`, finds it at any depth. All domain or similar fields migrate into slugs, using any namespaces after their schema kind.

## Ids are letkajenkka paths

Raised without a question, on the hierarchical ids.

Decision: everything here is letkajenkka spec, so the ids are letkajenkka paths. Querying the namespaces, nodes and segments is a letkajenkka query: globbable, conforming to the spec, and open to inline arrays and every other selector of the standard.

## Where the tickets live

Raised without a question.

Decision: this is to be finished before real work but after the larger v2 work. A homma content repository keeps its tickets and rows in homma's implementation of the mockspace registry, and the tracker that stood beside it goes in full.

## One framework

Raised without a question.

Decision: homma adopts, down the line, the mockspace tools framework for its tools, and takes into itself the other related things that mockspace does, such as the agent pipeline. Much of what homma does better is ported upstream, such as the concept of elaboration and rule cards. Homma workspaces then gain lints and Rust support for tools. Upstream, mockspace is to support nutshell and posix shell tools and lints fully, not only Rust. The two are unified on the mockspace standards and their crates are shared, each taking the best parts of the other. This removes duplicated and disjoint code and its upkeep: a fix to mockspace lints also reaches homma, and a fix to homma's hook framework improves every mockspace. When the two conform fully, no separate paths are needed for mockspace child repos. A workspace, a mockspace and a project use the same paths, abstractions, verbs and behaviour, and a fix in either reaches both.

## No forge feature

Question: what guards the boundary of a repository. Options: a stamp hook with a periodic audit; a paid plan with the forge's rulesets; a guard only once the repository is public.

Decision: nothing in the pipeline depends on a forge's features, whether the repository is public or not, GitHub's included. The move from `dev` to `main` is described generally to fit any forge or git host procedure and falls back to an internal pull request flow that uses the same machinery as promotions. A forge's pull request is at most a mirror of it.

## A repository is self-contained

Question: how homma's canon speaks, given that homma is public and the names of the private workspace around it and the maintainer's words are not. Options: two tiers, neutral rows in homma and the workspace's own rows in the workspace's registry; neutral rows citing the workspace by reference; rows quoting inline, the registry hidden first.

Decision: a repository cannot reference the workspace. The seam is not bidirectional: a repository can contain no reference that cannot be resolved within it, as with symlinks. What concerns mockspace is tucked away into its own custom refs before this work starts, so nothing named remains at the public end, only the harness and the abstract, general homma content as intended.

This is not a special rule for homma. Every repository is self-contained: it holds no reference, citation, path or link that cannot be resolved inside it, as no symlink may point out of it. The seam runs one way. Only a repository that is by nature a workspace reaches across, and even a workspace generalises what it finds instead of hard-coding which repositories or files are there.
