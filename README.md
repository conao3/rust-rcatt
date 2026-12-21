<p align="center"><img src="docs/assets/banner.png" alt="rcatt: A tiny Rust program that copies standard input to standard output" width="880"></p>
<p align="center"><strong>A tiny Rust program that copies standard input to standard output</strong></p>
<p align="center"><a href="https://github.com/conao3/rust-rcatt/stargazers"><img src="https://img.shields.io/github/stars/conao3/rust-rcatt?style=flat" alt="GitHub stars"></a></p>
<p align="center"><a href="#installation">Installation</a> | <a href="#usage">Usage</a> | <a href="#performance">Performance</a> | <a href="#license">License</a></p>
<h1>rcatt</h1>

rcatt is a small, dependency-free utility for copying bytes to standard output.
It uses Rust's `io::copy` with locked standard streams. It does not decode or
modify the input.

## Installation

```sh
cargo install rcatt
```

Or build from source with `cargo build --release`.

## Usage

```sh
# With no arguments, copy standard input
printf 'Hello, World\n' | rcatt
rcatt < input.txt

# Join files, with standard input inserted where '-' appears
printf 'middle\n' | rcatt first.txt - last.txt

# Copy a file whose name begins with a dash
rcatt -- -notes.txt

rcatt --help
rcatt --version
```

File operands are copied in order, without separators. A literal `-` reads
standard input; use `./-` for a file named `-`. Repeated `-` operands read
from the same stream without rewinding it.

The command reports invalid options on standard error and exits with status
2. It stops at the first I/O error and exits with status 1; bytes already
copied are not undone. A closed output pipe exits quietly with status 0, so
`rcatt` can be used upstream of commands that stop reading early.

## Performance

These historical measurements, taken with `pv` on one system, are an
example rather than a performance guarantee:

| Implementation | Throughput |
|----------------|------------|
| Baseline pipeline (`yes \| pv`) | 5.14 GiB/s |
| rcatt | 4.52 GiB/s |
| GNU cat 9.1 | 2.78 GiB/s |

To measure on your system, run each command briefly and interrupt it with
Ctrl-C:

```sh
cargo build --release
yes | pv -F '  %a' > /dev/null
yes | target/release/rcatt | pv -F '  %a' > /dev/null
yes | cat | pv -F '  %a' > /dev/null
```

## Development

```sh
cargo test --locked --offline --all-targets
cargo fmt --all --check
cargo clippy --locked --offline --all-targets -- -D warnings
```

## Release

Register `conao3/rust-rcatt` and `release.yml` as a trusted publisher on crates.io without an environment.
From the repository root, run:

```sh
gh workflow run release.yml --ref master -f version_bump=patch
```

Choose `patch`, `minor`, or `major`. The workflow verifies the package, pushes the
version commit and tag together, publishes to crates.io via OIDC, and creates a GitHub Release.

## License

Apache-2.0
