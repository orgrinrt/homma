//! Does a release build carry the directory it was built in, and does remapping
//! the build's prefixes take every such path out of the bytes?
//!
//! The binary panics through its own code and through a dependency's, so both
//! source locations are compiled in. Whether a path survives is read off the
//! built file by the commands `FINDINGS.md` records, not by this program.

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.len() > 3 {
        panic!("too many arguments");
    }
    println!("{}", sketch_dep::first(&args));
}
