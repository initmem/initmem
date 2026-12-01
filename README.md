# initmem

A file-based memory protocol for agents. Keep one shared memory list, put longer notes in topic files, and let each agent use its own persistent entry point.

[中文](docs/zh/README.md) · [Website](https://initmem.com/) · [Read the protocol](docs/INITMEM.md)

## Set up or upgrade with an agent

Open your agent in the project directory. Click the copy button in the upper-right corner of the code block, then paste the prompt into the agent and send it. Use the same prompt for a new setup or an upgrade.

```text
Set up the initmem memory protocol in the current directory. Download https://initmem.com/INITMEM.md to a temporary location. Verify that the download succeeded and has YAML frontmatter with `name: initmem memory protocol` and the heading “# initmem memory protocol”, then read the full text. If the download fails, stop and explain why.

Inspect the existing protocol, memory list, topic files, and the persistent entry point you actually load. For a new setup, save the downloaded text as INITMEM.md and use MEMORY.md as the default list. Reuse an identical protocol. If a local version differs, preserve a recoverable copy and compare the texts before merging. Keep local customizations. If a filename already serves another purpose, choose an unused path.

To integrate existing memories, protect the full current contents of each file before changing it. Keep the authoritative list, merge entries by meaning, and preserve evidence, conditions, and unresolved disagreements. Identify initmem in the entry point and link to the actual protocol and list. Check affected links and report the paths and changes.
```

For offline setup, copy the [protocol](docs/INITMEM.md) and [memory list template](docs/MEMORY.md) to unused paths in your project. Link both files from the persistent instructions your agent loads.

## Use project memory

Ask your agent in plain language. These examples use a unit test command. Substitute the command your project actually uses.

- **Save a decision.** “We've confirmed that this project uses `npm test` for unit tests. Remember that for future sessions.”
- **Look it up in a new session.** “How do I run unit tests in this project? Check project memory and show me the entry you used.”
- **Revise a decision.** “We've switched to `pnpm test` for unit tests. Update the existing entry and any notes that refer to it.”
- **Tidy the list.** “Review project memory, merge duplicate entries, fix broken links, and tell me which disagreements still need my input.”

Usually, telling your agent what to remember, recall, or tidy up is enough. You can use your own words.

## Publishing

1. Set the version and release date in both protocol files. Publish a `v0.1.x` GitHub Release with an English title and notes. Manually attach only `docs/INITMEM.md` as `INITMEM.en.md` and `docs/zh/INITMEM.md` as `INITMEM.zh-CN.md`.
2. Run `pages.yml` from `main`. It deploys `docs/` with the validated protocol files from the latest Release.
3. Check the version on both homepages and compare the [English](https://initmem.com/INITMEM.md) and [Chinese](https://initmem.com/zh/INITMEM.md) downloads byte for byte with their Release assets.

## License

MIT. See [LICENSE](LICENSE).
