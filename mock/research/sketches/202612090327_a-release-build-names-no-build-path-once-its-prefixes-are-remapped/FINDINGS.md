# Sketch findings: a release build names its build path only for code outside the build's root, and remapping that prefix takes it out

**Date:** 2026-12-09
**Outcome:** WORKS
**Unblocks:** the release's build of a built file remaps the checkout's root and the cargo home, so the published file names no path of the machine that built it

## Hypothesis
A release build of a binary compiles source locations into its bytes (panic locations), and some of them are absolute paths of the building machine. `--remap-path-prefix` given for the directory holding those sources replaces them. Settled by building a binary whose own code and a dependency's code both panic, and reading the built file's strings for the build directory, without and with the remap.

## What was tried, in order
Toolchain: `rustc 1.98.0-nightly (57d06900f 2026-05-27)`, the repository's pin, built from inside `mock/research/sketches/`. Build directory: a target directory outside the sketch. Profile: release.

1. One cargo workspace whose root is the package, with the dependency `dep/` inside that root (`path = "dep"`). `cargo build --release` gave `Finished release profile [optimized]`. `strings -a` on the binary, filtered for the source files: only `src/main.rs` and `dep/src/lib.rs`, both relative. A count of the building machine's home directory in the bytes: 0. Paths of std read `/rustc/57d06900fd7d9ee06d3a7f323bb77f17ab3cfaf8/library/...` and `/rust/deps/rustc-demangle-0.1.27/src/lib.rs`, which are the toolchain's own remaps. Result: cargo names a package under the workspace root by a relative path, so this layout could not show the failure.
2. The package moved to `bin/` with its own `[workspace]`, and the dependency left outside that root (`path = "../dep"`), standing in for a registry or git checkout. `cargo build --release` finished. The strings held `src/main.rs` and `<the sketch directory>/dep/src/lib.rs` with the directory written out in full, an absolute path of the building machine. sha256 `01e351b710c0e0a7fbbb7aa69d0062916dc63f7358357f0ba36db2b23a0eeb32`. This is the failure the remap must remove, shown present.
3. Same tree, `RUSTFLAGS=--remap-path-prefix=<the sketch directory>=/build cargo build --release`. Output: `Compiling sketch-dep v0.0.0 (...)`, `Compiling sketch-a-release-build-names-no-build-path v0.0.0 (...)`, `Finished release profile [optimized] target(s)`. The strings held `/build/dep/src/lib.rs` and `src/main.rs`; the count of the home directory was 0. sha256 `18102eb71b7919cae6b7f1c878e32146a8434d23c9b169ea8f7c440d1cc43ed6`. Run with no argument, the binary panicked with `thread `main` panicked at /build/dep/src/lib.rs:8:17: no argument`, so the remapped path is the one a user sees.

## The result
- A release build compiles the absolute path of every source outside the build's workspace root into the binary. Sources under the root are named relative to it.
- A `--remap-path-prefix=<dir>=<replacement>` for that directory, passed through `RUSTFLAGS`, replaces every such path. No other path of the machine remains in the bytes.
- The toolchain's own sources are already remapped by the toolchain.
- So a release that builds a file to publish passes a remap for each directory its sources come from outside the root, at least the cargo home (registry and git checkouts), plus the checkout's root to be safe.

## What is NOT established
- A registry or git dependency under `$CARGO_HOME` was not built. The stand-in was a path dependency outside the root. The mechanism is the same, but it was not run.
- `cargo install --git`, which a launcher's build from source uses, was not tried. Its root sits under the cargo home, so its own sources may be absolute too.
- Not tested: paths a dependency embeds through `env!("CARGO_MANIFEST_DIR")` or a build script's `OUT_DIR`, which `--remap-path-prefix` may not reach, and debug info under a profile that keeps it.
- Whether two builds of one commit give the same bytes.
- The engine itself was not built.

