<img src="docs/avatar.png" width="72" height="72" alt="initmem">

# initmem

No database. No extra tools. initmem uses a pure Markdown protocol to give any of your projects persistent memory—human-readable and editable, seamlessly compatible with any AI agent.

[中文](docs/zh/README.md) · [Website](https://initmem.com/) · [Read the protocol](docs/INITMEM.md)

## Behind the name

The name initmem brings together init (short for initialize) and memory.

We often begin before we have a blueprint. A developer runs `git init` to start a repository. A child lays out a sheet of paper to draw on. We grab a shopping cart as we walk into a supermarket. Each is an easy first step, even before we know what we want to write, draw, or buy.

With initmem, keeping a memory can start just as easily. You can think of it as a lightweight way to remember, a simple memory protocol, or a framework to build on.

Many things that go a long way begin with a small step like these.

## Set up or upgrade with an agent

Send this to an agent that can read and write files in your workspace.

```text
Use https://initmem.com/ to set up the initmem memory system in this workspace.
```

<details>
<summary>Full setup prompt</summary>

```text
Set up the initmem memory system in this workspace. Download https://initmem.com/INITMEM.md to a temporary location. Check the YAML name `initmem memory protocol` and heading “# initmem memory protocol”, then read the full text. If the download or validation fails, stop and explain why.

Follow the protocol to set up memory. Inspect the persistent entry point you actually load, reuse the authoritative list, and protect existing files and local customizations. For a new setup, default to INITMEM.md and MEMORY.md, choosing unused paths if either name is taken. For an existing setup, follow the update rules.

Configure the protocol’s brief index for retrieval, updates, and checks before and after writing in the persistent entry point you actually load. Verify its section links and list path. If the list contains a supported conclusion, give me one question I can ask in a fresh conversation.
```

</details>

For offline setup, copy the [protocol](docs/INITMEM.md) and [list template](docs/MEMORY.md) to unused paths. Follow the setup section to configure the entry point and check its references. Once installed, ask “Update initmem” to upgrade.

## Everyday use

- **Remember** “Remember that our book club only books a venue for in-person meetings.”
- **Ask next time** “Our next book club meeting is online. Do we need to book a venue?”
- **Revise** “Starting next month, we only book a venue for in-person meetings of more than ten people. Remember that change.”
- **Tidy one topic** “Tidy up just the book club notes.”
- **Undo a change** “Undo the change I just made to our booking rule.”

## Publishing

1. Set the version and release date in both protocol files. Publish a `v0.1.x` GitHub Release with an English title and notes. Manually attach only `docs/INITMEM.md` as `INITMEM.en.md` and `docs/zh/INITMEM.md` as `INITMEM.zh-CN.md`.
2. Run `pages.yml` from `main`. It deploys `docs/` with the validated protocol files from the latest Release.
3. Check the version on both homepages and compare the [English](https://initmem.com/INITMEM.md) and [Chinese](https://initmem.com/zh/INITMEM.md) downloads byte for byte with their Release assets.

## License

MIT. See [LICENSE](LICENSE).
