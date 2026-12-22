# src changelist

The source of `202612112230-vown_changelist.doc.lock.md`, all of it in `mock/crates/homma-engine/src/cmd/nudge/`.

## Part 1: the tests

- `tests/marker.rs`: new, `a_stop_of_a_shell_call_names_each_character_its_marker_call_cannot_hold`, the clause compared whole, so a character left out, added or misspelt fails; `each_character_the_stop_names_in_a_reason_makes_the_marker_call_answer_nothing`, each character alone and a second line, with no command after it, every case run and every failure said, and the same reason restated after the command taken as the control for each but the second line; `a_stop_of_another_tool_says_one_line_and_names_no_character`, with a marker call of that tool holding every character taken and one of two lines answering nothing.

The first and the third fail against the message as it was; the second holds the reading, which does not change, and is seen failing with each character taken out of the list.

## Part 2: the clause

- `marker.rs`: `RUNS_MORE` as it is, and `kept_out`, new, its entries but the newline as a person reads them.
- `mod.rs`, `stop_text`: for the shell, a sentence after the two forms, with `kept_out`; for another tool, that the text is one line.

## Part 3: the record

- `mock/test-history/`: the run's record of `homma-engine`.
