# ttree

**ttree** is a colorful, fast directory tree viewer written in Rust.

## Features

- Unicode tree connectors and color-coded file types.
- Directories sorted before files.
- Limit traversal depth with `--level`.
- Hidden-file inclusion, directories-only mode, and optional symlink following.
- Directory and file totals at the end.

## Installation

Install the [Rust toolchain](https://www.rust-lang.org/tools/install), then:

```bash
git clone https://github.com/asimawdah/ttree.git
cd ttree
cargo install --path .
```

Or build a standalone release binary:

```bash
cargo build --release
./target/release/ttree --help
```

## Usage

```bash
ttree
ttree ~/projects
ttree -L 2
ttree -a
ttree --dirs-only
ttree --follow-links
ttree --no-color
```

## Options

| Option | Description |
|---|---|
| `-L, --level N` | Maximum depth (root is depth zero) |
| `-a, --all` | Include hidden entries |
| `-d, --dirs-only` | Display directories only |
| `-f, --follow-links` | Follow symbolic links to directories |
| `--no-color` | Disable colors |
| `-h, --help` | Show help |
| `-V, --version` | Show version |

## Development

```bash
cargo fmt --all
cargo clippy --all-targets -- -D warnings
cargo test
cargo build --release
```

## License

MIT. See [LICENSE](LICENSE).
