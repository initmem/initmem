# initmem

A file-based memory protocol for agents. Keep one shared memory list, put longer notes in topic files, and let each agent use its own persistent entry point.

[Copy the setup prompt](https://initmem.com/) · [Read the protocol](docs/INITMEM.md) · [中文](docs/zh/README.md)

## Set up with an agent

Open the setup page and copy its prompt into an agent with access to your files. The prompt covers both new memory lists and existing notes. To use the protocol offline, copy the protocol and list template from the same language directory and point your agent's persistent instructions at both files. [Memory list template](docs/MEMORY.md)

## Optional CLI

Build with Rust 1.84 or later using `cargo build --release --offline`. Run `target/release/initmem --help` for options (including `-y`/`--yes` to skip confirmation and `-V`/`--version`). The initializer previews changes, asks for confirmation, and backs up any existing modified files under `.initmem/backups/` before rewriting them. It uses AGENTS.md as the memory list and installs a managed protocol block.

## Publishing

GitHub Pages serves the docs directory on main. The English page and protocol live at its root. Chinese files live under zh/. Edit the protocol in place so downloads and the CLI share the same English source.

## License

MIT. See [LICENSE](LICENSE).
