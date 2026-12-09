//! A dependency whose panic carries its source location, so the file's path is
//! compiled into whatever links it, as a dependency's panic would be.

/// Refuses an empty argument list with a panic, whose message names this file.
pub fn first(args: &[String]) -> &str {
    match args.first() {
        Some(a) => a,
        None => panic!("no argument"),
    }
}
