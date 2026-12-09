//! Whether a deny line made from a command's leading words can match a word
//! written inside a commit message, under the matching the host's published
//! permission documentation states for a shell rule: the whole command text,
//! `*` standing for any text, spaces included, and no `*` an exact command.
//! Beside it, whether a matcher over shell words that keeps a quoted word
//! whole refuses a denied option and passes the same word inside a message.
//!
//! Run with `cargo run`, and with `cargo run -- --break` to strip the quotes
//! before an option is compared, which must make the message case refused.

/// The documented glob: `*` matches any text, everything else as written.
fn glob(pattern: &str, text: &str) -> bool {
    let p: Vec<char> = pattern.chars().collect();
    let t: Vec<char> = text.chars().collect();
    let (mut i, mut j, mut star, mut mark) = (0, 0, None, 0);
    while j < t.len() {
        if i < p.len() && p[i] == '*' {
            star = Some(i);
            mark = j;
            i += 1;
        } else if i < p.len() && p[i] == t[j] {
            i += 1;
            j += 1;
        } else if let Some(s) = star {
            i = s + 1;
            mark += 1;
            j = mark;
        } else {
            return false;
        }
    }
    while i < p.len() && p[i] == '*' {
        i += 1;
    }
    i == p.len()
}

/// The lines a denial of `words` gives the host: the words alone, and the
/// words with anything after them. No `*` stands before a word.
fn lines_of(words: &[&str]) -> Vec<String> {
    let w = words.join(" ");
    vec![w.clone(), format!("{w} *")]
}

/// The command split into shell words, a quoted word kept whole with its
/// quotes, so `"--no-verify"` is not the word `--no-verify`.
fn words(command: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut quote: Option<char> = None;
    for c in command.chars() {
        match quote {
            Some(q) => {
                cur.push(c);
                if c == q {
                    quote = None;
                }
            },
            None if c == '"' || c == '\'' => {
                quote = Some(c);
                cur.push(c);
            },
            None if c.is_whitespace() => {
                if !cur.is_empty() {
                    out.push(std::mem::take(&mut cur));
                }
            },
            None => cur.push(c),
        }
    }
    if !cur.is_empty() {
        out.push(cur);
    }
    out
}

/// A denial of `lead` and, where given, any one of `options` standing as a
/// word of its own after them.
fn denied(command: &str, lead: &[&str], options: &[&str], broken: bool) -> bool {
    let w = words(command);
    if w.len() < lead.len() || w.iter().zip(lead).any(|(a, b)| a != b) {
        return false;
    }
    if options.is_empty() {
        return true;
    }
    w[lead.len() ..].iter().any(|x| {
        let x = if broken { x.trim_matches(|c| c == '"' || c == '\'') } else { x };
        options.contains(&x)
    })
}

fn main() {
    let broken = std::env::args().any(|a| a == "--break");
    let message = r#"git commit -m "fix: restore the file the last commit removed""#;
    let restore = "git restore src/lib.rs";

    println!("== the host's documented matching");
    for rule in ["git * restore*", "git restore", "git restore *"] {
        for cmd in [message, restore] {
            println!("{:<16} {:<58} {}", rule, cmd, glob(rule, cmd));
        }
    }
    println!(
        "lines of [git, restore]: {:?}",
        lines_of(&["git", "restore"])
    );
    let any = lines_of(&["git", "restore"])
        .iter()
        .any(|l| glob(l, message));
    println!("a line of [git, restore] matches the message: {any}");

    let rule = "git commit * --no-verify *";
    let msg2 = r#"git commit -m "never pass --no-verify here" -q"#;
    println!("{:<28} {:<48} {}", rule, msg2, glob(rule, msg2));

    println!("== the words matcher, broken = {broken}");
    for cmd in [
        "git commit --no-verify -m x",
        r#"git commit -m "--no-verify""#,
        r#"git commit -m "fix: say --no-verify""#,
        "git status",
    ] {
        println!(
            "{:<40} {}",
            cmd,
            denied(cmd, &["git", "commit"], &["--no-verify"], broken)
        );
    }
}
