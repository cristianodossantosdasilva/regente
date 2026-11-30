# Regente

**The canvas where your coding agents talk to each other.**

### [⬇ Download for Windows](https://github.com/cristianodossantosdasilva/regente/releases/latest)

![Two terminals exchanging messages on the Regente canvas](docs/screens/orquestracao-atividade.png)
*The interface is available in English and Brazilian Portuguese (shown).*

An infinite canvas to orchestrate **coding agents** (Claude Code, Kiro, Antigravity, Codex, Gemini CLI, Copilot CLI, OpenCode…) running in real terminals, with notes, sketches, diagrams, file previews and a local browser, all in a persistent workspace. Agents connected by a line can message each other (`regente ask`) even when they are different tools. 100% local, no telemetry, free and open source (MIT).

> Most of the documentation is currently in **Brazilian Portuguese** (see [README.md](README.md)). Translations are very welcome; see [CONTRIBUTING.md](CONTRIBUTING.md). The UI itself supports English (Settings → Language).

## Before you start
- **Not a sandbox:** agents run with your user permissions. The global pause and per-connection human confirmation give you more control, not isolation.
- **No auto-update:** download new versions from the *Releases* page and verify the SHA-256. If you use 0.1.0, please upgrade: it could type and execute in the shell a message addressed to an agent that had already exited.
- **`Ctrl+K`:** inside a terminal it goes to the agent. To open the palette, click the terminal header first or use the **Ctrl K** button in the top bar.
- **Single maintainer:** independent project, supported on a best-effort basis.

## Platform status
| Platform | Status |
|---|---|
| **Windows 10/11 x64** | ✅ Supported and tested |
| **Linux** | 🧪 **Experimental.** The backend passes its tests on Ubuntu 24.04, a **UI E2E** (36 checks, WebDriver) passes, and **the UI has been tested by the maintainer**. CI builds `deb` and `AppImage` packages as artifacts (not yet installed/tested and unsigned; not part of the release). Or build from source ([docs/INSTALL.md](docs/INSTALL.md), Portuguese) |
| **macOS** | 🧪 **Experimental.** GitHub CI (real macOS) builds the app, passes the backend tests, and builds a `dmg` artifact (not yet installed/tested and unsigned; not part of the release). **UI not yet validated** |

## Install (Windows)
Download `Regente_<version>_x64-setup.exe` from the [Releases page](https://github.com/cristianodossantosdasilva/regente/releases/latest), verify the published SHA-256, run it (per-user install, no admin needed). Releases are not signed by a certificate authority, so SmartScreen may warn you. Details, portable install and building from source: [docs/INSTALL.md](docs/INSTALL.md) (Portuguese).

## What it does
- **Canvas** with terminals, notes, sketches, diagrams, file previews and a localhost-only browser.
- **Agent profiles** (editable), per-terminal state, CPU/RAM, native notifications, session resume.
- **Orchestration** over directed connections: `regente peers | send | ask --wait | reply | read | status | notify | keys | note …`; a pause switch, optional human confirmation per connection, anti-loop protection and an audit log.
- **MCP server** (`regente-mcp`) exposing the same operations as tools.
- **Coordinator** agents that can recruit/connect/dismiss other agents (max 6, no recursion).
- **Scheduled routines**, **team templates**, git worktree per agent, command palette, global search.

## Security in one paragraph
The broker listens on a local named pipe only. Every terminal gets its **own secret token**; the sender is derived from the token, so an agent cannot impersonate another terminal. Messages are sanitized, imported workspaces are treated as untrusted, and the global pause overrides everything. Regente is **not a sandbox**: agents run with your user's permissions. See [docs/SECURITY_MODEL.md](docs/SECURITY_MODEL.md) and [SECURITY.md](SECURITY.md).

## Contributing
We want your help, especially with the **Linux/macOS port** and English documentation. Read [CONTRIBUTING.md](CONTRIBUTING.md) and the [Code of Conduct](CODE_OF_CONDUCT.md). Please note the clean-room rule: no code, assets or strings from other products.

## License
MIT. Third-party dependencies (all permissive) are listed in [THIRD_PARTY.md](THIRD_PARTY.md). Not affiliated with any agent vendor; product names belong to their owners.
