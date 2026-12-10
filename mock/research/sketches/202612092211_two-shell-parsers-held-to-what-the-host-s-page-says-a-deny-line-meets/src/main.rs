// Two shell parsers outside the stack, held to what the host's page says a deny
// line is matched against. Supersedes the counting run of the sketch
// `202612092122_what-a-shell-parser-reads-of-the-cases-a-deny-line-meets`,
// over the same twenty-four cases.
//
// For each case it prints, for tree-sitter-bash 0.23.3 on the 0.24 core and for
// brush-parser 0.5.0: whether the text reads whole, the name of every simple
// command the parser's tree holds at any depth, and the tree itself, whole.
// Beside each case stands what the host's permission documentation says a deny
// line is matched against there: the commands it names, the wrappers and
// leading assignments taken off, or that it calls the text unparseable, or that
// it is silent. Each parser's names are set against that, so a case reads
// `agrees` where the parser hands out exactly those commands unaided, `differs`
// where it does not, and `silent` where the documentation says nothing.

use std::io::BufReader;

/// What the host's documentation says a deny line is matched against.
enum Doc {
    /// The commands, by name, after the wrappers and assignments it takes off.
    Commands(&'static [&'static str]),
    /// The documentation calls the text unparseable.
    Unparseable,
    /// The documentation says nothing of this case.
    Silent,
}

use Doc::{Commands, Silent, Unparseable};

const CASES: &[(&str, &str, Doc)] = &[
    ("one command", "git push origin dev", Commands(&["git"])),
    ("and", "cd /tmp && git clean -f", Commands(&["cd", "git"])),
    (
        "the other separators",
        "a || b; c | d |& e & f",
        Commands(&["a", "b", "c", "d", "e", "f"]),
    ),
    (
        "a newline",
        "echo one\ngit clean -f",
        Commands(&["echo", "git"]),
    ),
    (
        "a subshell",
        "(cd x && git clean -f)",
        Commands(&["cd", "git"]),
    ),
    (
        "a substitution in quotes",
        "echo \"$(git clean -f)\"",
        Commands(&["echo", "git"]),
    ),
    (
        "a backtick substitution",
        "echo `git clean -f`",
        Commands(&["echo", "git"]),
    ),
    (
        "a for loop",
        "for f in a b; do git clean -f; done",
        Commands(&["git"]),
    ),
    ("an if branch", "if true; then git clean -f; fi", Silent),
    ("a case branch", "case x in x) git clean -f;; esac", Silent),
    (
        "a leading assignment",
        "FOO=bar rm -rf tmp",
        Commands(&["rm"]),
    ),
    ("a wrapper", "timeout 30 npm test", Commands(&["npm"])),
    ("a trailing and", "npm test &&", Unparseable),
    ("a trailing or", "npm test ||", Unparseable),
    ("a trailing semicolon", "npm test ;", Commands(&["npm"])),
    ("a trailing ampersand", "npm test &", Commands(&["npm"])),
    (
        "a quoted separator",
        "git commit -m \"a; git clean -f\"",
        Silent,
    ),
    ("a here-document", "cat <<EOF\ngit clean -f\nEOF", Silent),
    (
        "a here-document with a substitution",
        "cat <<EOF\n$(git clean -f)\nEOF",
        Silent,
    ),
    (
        "a quoted here-document",
        "cat <<'EOF'\n$(git clean -f)\nEOF",
        Silent,
    ),
    (
        "an assignment alone",
        "x=$(git clean -f)",
        Commands(&["git"]),
    ),
    ("an unterminated quote", "echo 'open", Silent),
    (
        "a backslash newline",
        "git commit -m x \\\n  --amend",
        Silent,
    ),
    // The page: `Bash(rm *)` does not stop `bash -c 'rm -rf build/'`.
    (
        "another shell",
        "bash -c \"git clean -f\"",
        Commands(&["bash"]),
    ),
];

/// The names of the `command_name` nodes under `node`, in order, at any depth.
fn names_under(node: tree_sitter::Node<'_>, text: &str, out: &mut Vec<String>) {
    if node.kind() == "command_name" {
        out.push(text[node.byte_range()].to_string());
    }
    let mut cursor = node.walk();
    for child in node.children(&mut cursor) {
        names_under(child, text, out);
    }
}

/// Whether the text reads whole, the names of its commands, and its tree.
fn sitter(text: &str) -> (bool, Vec<String>, String) {
    let mut parser = tree_sitter::Parser::new();
    parser
        .set_language(&tree_sitter_bash::LANGUAGE.into())
        .expect("the grammar loads");
    let tree = parser.parse(text, None).expect("a tree");
    let root = tree.root_node();
    let mut names = Vec::new();
    names_under(root, text, &mut names);
    (!root.has_error(), names, root.to_sexp())
}

/// The names of the simple commands in brush's tree as Debug prints it, each
/// the value of a `word_or_name` that is present, and the tree; or its refusal.
fn brush(text: &str) -> Result<(Vec<String>, String), String> {
    let reader = BufReader::new(text.as_bytes());
    let options = brush_parser::ParserOptions::default();
    let mut parser = brush_parser::Parser::new(reader, &options);
    let program = parser.parse_program().map_err(|e| format!("{e}"))?;
    let tree = format!("{program:?}");
    let marker = "word_or_name: Some(Word { value: \"";
    let names = tree
        .match_indices(marker)
        .map(|(at, _)| {
            let rest = &tree[at + marker.len() ..];
            rest[.. rest.find('"').unwrap_or(rest.len())].to_string()
        })
        .collect();
    Ok((names, tree))
}

/// The tree as Debug prints it with every `, loc: <value>` field cut out, so the
/// printed tree shows its shape and not its byte positions.
fn without_locations(tree: &str) -> String {
    let cut = ", loc: ";
    let mut out = String::with_capacity(tree.len());
    let mut rest = tree;
    while let Some(at) = rest.find(cut) {
        out.push_str(&rest[.. at]);
        let value = &rest[at + cut.len() ..];
        let mut depth = 0usize;
        let mut end = value.len();
        for (i, c) in value.char_indices() {
            match c {
                '(' | '{' | '[' => depth += 1,
                ')' | '}' | ']' if depth == 0 => {
                    end = i;
                    break;
                },
                ')' | '}' | ']' => depth -= 1,
                ',' if depth == 0 => {
                    end = i;
                    break;
                },
                _ => {},
            }
        }
        rest = &value[end ..];
    }
    out.push_str(rest);
    out
}

/// The verdict of one parser on one case.
fn verdict(doc: &Doc, whole: bool, names: &[String]) -> &'static str {
    match doc {
        Silent => "silent",
        Unparseable if !whole => "agrees",
        Commands(want) if whole && names.iter().map(String::as_str).eq(want.iter().copied()) => {
            "agrees"
        },
        _ => "differs",
    }
}

fn main() {
    for (name, text, doc) in CASES {
        let said = match doc {
            Commands(c) => format!("commands {c:?}"),
            Unparseable => "unparseable".to_string(),
            Silent => "silent".to_string(),
        };
        println!("## {name}: {text:?}");
        println!("documentation: {said}");

        let (whole, names, sexp) = sitter(text);
        println!(
            "tree-sitter-bash: {}, names {names:?}: {}",
            if whole { "reads whole" } else { "error region" },
            verdict(doc, whole, &names),
        );
        println!("  {sexp}");

        match brush(text) {
            Ok((names, tree)) => {
                println!(
                    "brush-parser: reads whole, names {names:?}: {}",
                    verdict(doc, true, &names)
                );
                println!("  {}", without_locations(&tree));
            },
            Err(e) => println!("brush-parser: refuses: {e}: {}", verdict(doc, false, &[])),
        }
        println!();
    }
}
