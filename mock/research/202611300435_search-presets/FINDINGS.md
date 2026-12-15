# What the index crate's layer offers a search preset

Read against the index crate's trunk at the commit `mock/Cargo.lock` pins for `muisti`.

## What it offers

- `layer::Narrowing` is one list of clauses, carried by `Question::narrowing` to every member of a question and of a listing. Two narrowings compose by appending (`Narrowing::and`), and a narrowing keeps what every clause keeps.
- `Narrowing::field(name, values)` appends the clause one row field names, from its values as text. `Narrowing::from_row` builds one from a whole row and refuses a field named twice. The names are `Narrowing::FIELDS`: `under`, `class`, `since`, `until`, `spoken`, `phrase`, `newest`.
- Refusals, each naming the field and the value: a name it does not know, a list field with no value, an empty `under` prefix, a class label no class has, a day in neither `YYYY-MM-DD` nor `<n>d`, a date no calendar has, a flag of neither `true` nor `false`, several values for a field of one.
- `Day::Ago(n)` is so many days before today, so `<n>d` counts back from today and `0d` is today alone. A window of the last three days counting today is `since = "2d"`.
- Two `since` clauses keep the later of the two (`Narrowing::window` takes the latest since and the earliest until), so a second clause of one field can only narrow.
- A question with no words is a listing: every member's `Layer::list` of what the narrowing keeps, folded by content hash and merged by the day each last changed, latest first and undated last, ties in member order and then each member's own. A corpus lists by the days its documents carry; one asked under `class` or `spoken` answers with a caveat and lists nothing.
- `under` keeps a repository's commits that changed a path under the prefix, beside the files under it.
- The crate's own command line (`muisti-engine/src/flags.rs`) takes each field as a flag of its name, gathers a repeated `--under` or `--class` and a comma list of classes into one field, and hands the fields to `Narrowing::from_row`. homma's flags follow the same shape through clap.

## What it lacks

- A listing with no bound. `layer::across` and the listing hold each member's passages in a `Vec::with_capacity(q.limit)`, so a limit of `usize::MAX` overflows the capacity and panics. A listing that wants every hit has to name a finite limit; homma gives a listing `listing_limit` under `[search]`, a thousand by default, in place of every hit.
- A way to ask, of a field name, whether it is a flag, so a caller can say a field set `true` by its name alone. homma says any field whose one value is `true` by its name, which reads oddly only for an `under` prefix spelled `true`.
