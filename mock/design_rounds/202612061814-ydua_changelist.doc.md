# doc changelist

Files the round in `202612061814-ydua_topic.a-small-model-call-goes-through-the-api-first.md`.

CHANGE mock/DESIGN.md.tmpl: the summarising pass FROM one isolated run of the product's command, homma reading and storing no credential TO a call through the model API first with the key read by name from the environment, a fall back to that run where there is no key, the credits are out or the API cannot be reached, with one line saying so, and any other answer of the API a failed call; the table of answers, the size over which no call goes to the API, the one cache keyed alike for both paths, and no empty answer kept
CHANGE mock/crates/homma-api/DESIGN.md.tmpl: `SummaryConfig` FROM `enabled`, `command` and `model` TO those and `api_key_env`, `api_url` and `api_model` with their defaults
CHANGE mock/crates/homma-core/README.md.tmpl: the mechanism layer's summary gains the one call of a model API, with its credit and fault answers told apart and the key kept out of every text it makes
CHANGE mock/crates/homma-engine/README.md.tmpl: the `summarise` and `ask` sentences FROM a small model alone TO a small model reached through the API first

## Open topics this round was filed

- `a-small-model-call-goes-through-the-api-first`: this round's own; every decision is in the changes above.
