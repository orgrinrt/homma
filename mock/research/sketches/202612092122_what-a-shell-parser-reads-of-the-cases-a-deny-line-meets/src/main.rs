// What two shell parsers outside the stack read of the cases a deny line meets.
//
// For each case it prints, for tree-sitter-bash 0.23.3 on the 0.24 core and for
// brush-parser 0.5.0: whether the text reads whole, and how many simple
// commands the parser's tree holds. tree-sitter's count is the `command` nodes
// of its tree at any depth; brush's is the `Simple(` nodes of its tree as Debug
// prints it, at any depth. Neither count is homma's matching: the sketch says
// what each parser hands a caller, not what a deny line matches.

use std::io::BufReader;

const CASES: &[(&str, &str)] = &[
    ("one command", "git push origin dev"),
    ("and", "cd /tmp && git clean -f"),
    ("the other separators", "a || b; c | d |& e & f"),
    ("a newline", "echo one\ngit clean -f"),
    ("a subshell", "(cd x && git clean -f)"),
    ("a substitution in quotes", "echo \"$(git clean -f)\""),
    ("a backtick substitution", "echo `git clean -f`"),
    ("a for loop", "for f in a b; do git clean -f; done"),
    ("an if branch", "if true; then git clean -f; fi"),
    ("a case branch", "case x in x) git clean -f;; esac"),
    ("a leading assignment", "FOO=bar rm -rf tmp"),
    ("a wrapper", "timeout 30 npm test"),
    ("a trailing and", "npm test &&"),
    ("a trailing or", "npm test ||"),
    ("a trailing semicolon", "npm test ;"),
    ("a trailing ampersand", "npm test &"),
    ("a quoted separator", "git commit -m \"a; git clean -f\""),
    ("a here-document", "cat <<EOF\ngit clean -f\nEOF"),
    (
        "a here-document with a substitution",
        "cat <<EOF\n$(git clean -f)\nEOF",
    ),
    (
        "a quoted here-document",
        "cat <<'EOF'\n$(git clean -f)\nEOF",
    ),
    ("an assignment alone", "x=$(git clean -f)"),
    ("an unterminated quote", "echo 'open"),
    ("a backslash newline", "git commit -m x \\\n  --amend"),
    ("another shell", "bash -c \"git clean -f\""),
];

fn sitter(text: &str) -> (bool, usize, String) {
    let mut parser = tree_sitter::Parser::new();
    parser
        .set_language(&tree_sitter_bash::LANGUAGE.into())
        .expect("the grammar loads");
    let tree = parser.parse(text, None).expect("a tree");
    let root = tree.root_node();
    let sexp = root.to_sexp();
    let commands = sexp.matches("(command ").count();
    (!root.has_error(), commands, sexp)
}

fn brush(text: &str) -> Result<usize, String> {
    let reader = BufReader::new(text.as_bytes());
    let options = brush_parser::ParserOptions::default();
    let mut parser = brush_parser::Parser::new(reader, &options);
    match parser.parse_program() {
        Ok(program) => Ok(format!("{program:?}").matches("Simple(").count()),
        Err(e) => Err(format!("{e}")),
    }
}

fn main() {
    for (name, text) in CASES {
        let (whole, commands, sexp) = sitter(text);
        let brush = match brush(text) {
            Ok(n) => format!("reads whole, {n} simple commands"),
            Err(e) => format!("refuses: {e}"),
        };
        println!("## {name}: {text:?}");
        println!(
            "tree-sitter-bash: {}, {commands} command nodes",
            if whole { "reads whole" } else { "error region" }
        );
        println!("  {sexp}");
        println!("brush-parser: {brush}");
        println!();
    }
}
