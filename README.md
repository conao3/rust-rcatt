<p align="center"><img src="docs/assets/banner.png" alt="rcatt: A tiny Rust program that copies standard input to standard output" width="880"></p>
<p align="center"><strong>A tiny Rust program that copies standard input to standard output</strong></p>
<p align="center"><a href="https://github.com/conao3/rust-rcatt/stargazers"><img src="https://img.shields.io/github/stars/conao3/rust-rcatt?style=flat" alt="GitHub stars"></a></p>
<p align="center"><a href="#quick-start">Quick start</a> | <a href="#usage">Usage</a> | <a href="#behavior">Behavior</a> | <a href="#license">License</a></p>
<h1>rcatt</h1>

Shell pipelines frequently need a predictable byte-stream concatenator with zero transitive dependencies and consistent edge-case handling. `rcatt` is a dependency-free `cat` replacement in Rust that streams raw bytes unmodified through `io::copy` on locked standard streams. It handles standard input placeholders, dash-prefixed filenames, and closed downstream pipes cleanly.

## Quick start

Install `rcatt` v0.2.1 from crates.io:

```bash
cargo install rcatt
```

Or build from source:

```bash
git clone https://github.com/conao3/rust-rcatt.git
cd rust-rcatt
cargo build --release
```

## Usage

```text
rcatt [--] [FILE ...]
```

### Examples

Copy standard input directly to standard output:

```bash
printf 'Hello, World\n' | rcatt
```

```text
Hello, World
```

Interleave files with standard input using `-`:

```bash
printf 'middle\n' | rcatt first.txt - last.txt
```

```text
<contents of first.txt>
middle
<contents of last.txt>
```

Read a filename starting with a hyphen using `--`:

```bash
rcatt -- -notes.txt
```

### Options

| Option | Description |
| --- | --- |
| `-h`, `--help` | Print usage information and exit |
| `-V`, `--version` | Print the `rcatt` version and exit |
| `--` | End option parsing so following arguments are treated as file paths |

## Behavior

- **Zero dependencies**: uses only the Rust standard library (`io::copy` with locked `stdin` and `stdout`).
- **Raw byte fidelity**: copies every byte unmodified without encoding conversion or line buffering changes.
- **Single-pass stdin**: `-` reads from standard input in argument order without rewinding.

### Exit codes

| Code | Meaning |
| --- | --- |
| `0` | Success, or downstream output pipe closed early (exits quietly) |
| `1` | I/O error while reading an input file or writing output |
| `2` | Invalid command-line option |

## License

Licensed under the Apache License 2.0. Maintained by `conao3`.
