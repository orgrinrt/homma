# doc changelist

Descends from `202612090433-enhd_topic.a-hooks-path-is-read-as-the-directory-it-names.md`, the round's
one topic. No other flat topic is in `design_rounds/`.

## mock/DESIGN.md.tmpl

A root document, changed in this window.

- CHANGE the paragraph on the per-repository half of the hooks, after the sentence that the workspace
  hook stays one file in one place: a new paragraph says how the configured hooks path is read. A
  relative value is taken against the repository's root. The longest ancestor of the path that exists
  is resolved through any link and the part after it is kept, so a path whose parent is not made yet
  is read as inside the directory it will be made in, and a path through a link to the clone is the
  one git's common directory spells. git-shook's dispatcher directory is recognised by that reading,
  by comparing the two, and never by a spelling.
- The readiness gate's paragraph, the hook run verb and the marker's two shapes are not changed: the
  design already says what each does, and the tree does it.

## mock/crates/homma-core

None. The crate has no design document of its own that speaks of the hooks path.

## Other flat topics

None beyond this round's one.

Verification, held by the source half: `a_path_whose_parent_is_missing_is_read_inside_the_clone` and
`a_path_through_a_link_to_the_clone_is_the_one_git_shook_generates`, each failing on the tree as it
stands and passing after.
