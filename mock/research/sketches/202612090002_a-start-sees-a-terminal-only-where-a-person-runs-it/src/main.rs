//! Whether a process can tell a person at a terminal from a caller with none.
//!
//! A start asks a person for a role only where its input is a terminal. This
//! prints, for the three standard streams, whether each is a terminal, as the
//! start would test it, and then what the start would do with that answer.

use std::io::IsTerminal;

fn main() {
    let input = std::io::stdin().is_terminal();
    let output = std::io::stdout().is_terminal();
    let error = std::io::stderr().is_terminal();
    println!("stdin terminal: {input}");
    println!("stdout terminal: {output}");
    println!("stderr terminal: {error}");
    if input {
        println!("a start here would ask for the role");
    } else {
        println!("a start here would not ask, and would not read its input");
    }
}
