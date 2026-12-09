//! Whether a deny line made from a command's leading words can match a word
//! written inside a commit message, under the matching the host's published
//! permission documentation states for a shell rule: the whole command text,
//! `*` standing for any text, spaces included, and no `*` an exact command.
//! Beside it, whether a matcher over shell words that keeps a quoted word
//! whole refuses a denied option and passes the same word inside a message.
//!
//! First, a deny line kept as written and the three lines an option gives
//! beside its leading words, over a quoted option, a wrapper and a leading
//! assignment, with the stripping the documentation names before a deny rule
//! is matched and the rule that a trailing ` *` also matches the bare command.
//!
//! Run with `cargo run`; with `cargo run -- --no-strip` to match with nothing
//! taken off, which must leave the wrapper and the assignment cases unmatched;
//! and with `cargo run -- --break` to strip the quotes before an option is
//! compared in the words matcher, which must make the message case refused.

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

/// The documented rule on a trailing ` *`: where it is the rule's only
/// wildcard, it also matches the bare command.
fn rule(pattern: &str, text: &str) -> bool {
    if glob(pattern, text) {
        return true;
    }
    match pattern.strip_suffix(" *") {
        Some(bare) if !bare.contains('*') => bare == text,
        _ => false,
    }
}

/// What the host's documentation says it takes off a command before a deny
/// rule is matched: any leading assignment, and the wrappers it names, with
/// the duration `timeout` takes. With `strip` false nothing is taken off.
fn stripped(command: &str, strip: bool) -> String {
    if !strip {
        return command.to_string();
    }
    let mut w: Vec<&str> = command.split(' ').collect();
    loop {
        match w.first().copied() {
            Some(x) if x.contains('=') && !x.starts_with('-') => {
                w.remove(0);
            },
            Some("timeout") => {
                w.drain(.. 2.min(w.len()));
            },
            Some("time" | "nice" | "nohup" | "command" | "builtin" | "noglob" | "xargs") => {
                w.remove(0);
            },
            _ => break,
        }
    }
    w.join(" ")
}

/// The second part: a deny line kept as written and an option line, over a
/// quoted option, a wrapper and an assignment, with the documented stripping
/// and without it.
fn second_part(strip: bool) {
    println!(
        "== a line as written, the stripping {}",
        if strip { "on" } else { "off" }
    );
    let lines = ["git restore *", "git commit * --no-verify*", "*hooksPath*"];
    let cmds = [
        "git restore",
        "timeout 30 git restore src/lib.rs",
        "FOO=1 git restore src/lib.rs",
        "git commit -m x --no-verify",
        r#"git commit "--no-verify" -m x"#,
        "git commit --no-verify -m x",
        r#"git commit -m "say --no-verify here""#,
        "git -c core.hooksPath=/x commit -m x",
    ];
    for cmd in cmds {
        let text = stripped(cmd, strip);
        let hit: Vec<&str> = lines.iter().copied().filter(|l| rule(l, &text)).collect();
        println!("{:<42} {:?}", cmd, hit);
    }
    // The three lines an option gives beside its leading words: the option
    // first, the option later with more after it, the option last.
    let opt = [
        "git commit --no-verify *",
        "git commit * --no-verify *",
        "git commit * --no-verify",
    ];
    println!("== the option lines {opt:?}");
    for cmd in [
        "git commit --no-verify",
        "git commit --no-verify -m x",
        "git commit -m x --no-verify",
        "git commit -m x --no-verify -q",
        r#"git commit "--no-verify" -m x"#,
        r#"git commit -m "say --no-verify here""#,
        "git commit -m x --no-verify-not",
        "git commit -m x",
    ] {
        let text = stripped(cmd, strip);
        let hit = opt.iter().any(|l| rule(l, &text));
        println!("{:<42} {}", cmd, hit);
    }
}

fn main() {
    second_part(!std::env::args().any(|a| a == "--no-strip"));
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
