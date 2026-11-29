# initmem

A file-based memory protocol for agents. Keep one shared memory list, put longer notes in topic files, and let each agent use its own persistent entry point.

[Copy the setup prompt](https://initmem.com/) · [Read the protocol](docs/INITMEM.md) · [中文](docs/zh/README.md)

## Set up with an agent

Open the setup page and copy its prompt into an agent with access to your files. The prompt covers starting a new memory list, integrating existing notes, and upgrading your local protocol (`INITMEM.md`). To use the protocol offline, copy the protocol and list template from the same language directory and point your agent's persistent instructions at both files. [Memory list template](docs/MEMORY.md)

## Publishing

GitHub Pages serves the `docs` directory on `main`. The English page and protocol live at its root. Chinese files live under `zh/`. Edit the protocol in place so the setup pages and downloads stay in sync.

## License

MIT. See [LICENSE](LICENSE).
