# Sketch findings: two shell parsers outside the stack, held case by case to what the host's documentation says a deny line is matched against, hand out most documented cases and neither takes a wrapper off; brush-parser keeps a substituted command as a word's text

**Date:** 2026-12-09
**Outcome:** WORKS
**Supersedes:** `202612092122_what-a-shell-parser-reads-of-the-cases-a-deny-line-meets`, over the same twenty-four cases.
**Unblocks:** what a reader of shell text must hand homma before a deny line on the shell tool can be answered: every simple command at any depth, with its assignments apart, its words and its place, or a refusal. Also what any such reader leaves to its caller: taking a wrapper off.

## Hypothesis
The question is which commands each parser hands out, unaided, compared with the commands the host's permission documentation says a deny line is matched against. Each case carries what the page says:
- the commands by name, after the wrappers and leading assignments it takes off;
- or that the text is unparseable (`&&` or `||` with nothing after it);
- or that the page is silent.

A call through another shell counts as spoken to: the page's table says `Bash(rm *)` "Doesn't stop … bash -c 'rm -rf build/'", so its command is `bash`. For each parser a case reads:
- `agrees` where its tree holds exactly the documented names in order, or where it refuses or flags an unparseable text;
- `differs` where it does not;
- `silent` where the page says nothing.

## What was tried, in order
`src/main.rs`, built and run from this directory under the repository's toolchain, `rustc 1.98.0-nightly (57d06900f 2026-05-27)`, with `cargo run -q`, exit 0. The versions are pinned to `tree-sitter` 0.24.7, `tree-sitter-bash` 0.23.3 and `brush-parser` 0.5.0. The whole output, both parsers' trees for every case, is `output.txt` beside this file, byte-equal to the run (`cmp`). Names are taken this way:
- tree-sitter: the `command_name` nodes at any depth.
- brush: the present `word_or_name` values of its tree as Debug prints it, with location fields cut out.

1. Agree under both parsers:
   - `git push origin dev` ["git"] and `cd /tmp && git clean -f` ["cd", "git"];
   - `a || b; c | d |& e & f` ["a" … "f"] and `echo one\ngit clean -f`;
   - `(cd x && git clean -f)` and `for f in a b; do git clean -f; done` ["git"];
   - `FOO=bar rm -rf tmp` ["rm"];
   - `npm test ;` and `npm test &` ["npm"];
   - `bash -c "git clean -f"` ["bash"].
2. `echo "$(git clean -f)"` and ``echo `git clean -f` ``: tree-sitter `names ["echo", "git"]: agrees`. brush `names ["echo"]: differs`, its tree holding `Word { value: "\"$(git clean -f)\""}`.
3. `x=$(git clean -f)`: tree-sitter `names ["git"]: agrees`. brush `names []: differs`, its tree holding `AssignmentWord(Assignment { name: VariableName("x"), value: Scalar(Word { value: "$(git clean -f)"})` and `word_or_name: None`.
4. `timeout 30 npm test`: both `names ["timeout"]: differs`.
5. `npm test &&` and `npm test ||`:
   - tree-sitter: `error region, names ["npm", ""]: agrees`, with `(command name: (command_name (MISSING word)))`;
   - brush: `refuses: syntax error at end of input: agrees`.
6. Cases where the page is silent:
   - `if true; then git clean -f; fi`: both ["true", "git"].
   - `case x in x) git clean -f;; esac`: both ["git"].
   - `git commit -m "a; git clean -f"`: both ["git"].
   - `cat <<EOF\ngit clean -f\nEOF`: both ["cat"].
   - `cat <<EOF\n$(git clean -f)\nEOF`: tree-sitter ["cat", "git"]; brush ["cat"] with `requires_expansion: true` and `doc: Word { value: "$(git clean -f)\n"}`.
   - `cat <<'EOF'\n$(git clean -f)\nEOF`: both ["cat"], brush with `requires_expansion: false`.
   - `echo 'open`: tree-sitter `error region, names ["echo"]`; brush `refuses: unterminated single quote at 1,6 (detected near line 1 col 11)`.
   - A backslash newline: both ["git"].
7. Shown able to fail: with the wrapper case's documented commands changed from ["npm"] to ["timeout"], both lines read `reads whole, names ["timeout"]: agrees`. Restored, they read `differs`, as in `output.txt`.

## The result
- **Totals:** of the 16 cases the page speaks to, tree-sitter-bash agrees on 15 and differs on the wrapper. brush-parser agrees on 12 and differs on the wrapper, both substitutions in a word, and the substitution in an assignment's value.
- **What both read alike:** every separator the page names, a subshell, a loop's body, a trailing `;` and `&`, a leading assignment set apart from the command's name, and a call through another shell as one command of that shell. In brush the assignment is `prefix: Some(CommandPrefix([AssignmentWord(…)]))`; in tree-sitter it is `(variable_assignment …)` beside `name:`.
- **Wrappers:** both leave a wrapper as the command's name, so taking a wrapper off is the caller's work under either.
- **Command substitution:**
  - brush-parser keeps it as the text of a word: in a word, in quotes, in an assignment's value and in a here-document's body. A command nested in one is not in its tree.
  - tree-sitter-bash hands such a command out in each of those places.
- **`npm test &&`:** brush refuses the text. tree-sitter hands out a command with a missing name beside an error flag, which its caller must check.
- **Where the page is silent:**
  - Both read a branch's condition as a command, and a quoted separator as one word.
  - Neither tree marks which commands lie in a condition rather than a body, other than by its own node kinds (`condition:` in tree-sitter, `condition:` and `then:` in brush).
  - Both read a here-document's body as no command. Only tree-sitter reads a substitution in an unquoted body as a command; brush marks the difference only by `requires_expansion`.

## What is NOT established
- How the host itself splits a command, and what it does where its page is silent.
- Arithmetic, `[[ ]]`, process substitution, `coproc` and function bodies, which no case holds.
- A command name holding a double quote: brush's names are cut from its Debug text at the next quote.
- Any timing, build cost or crate count, and any version other than those pinned.

