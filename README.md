<p align="center">
  <img src="assets/logo.png" alt="IntentFlow" width="280" />
</p>

<h1 align="center">IntentFlow</h1>

<p align="center">
  <strong>AI-agent and human shared memory layer for project intent</strong>
</p>

<p align="center">
  <a href="#installation">Installation</a> &bull;
  <a href="#quick-start">Quick Start</a> &bull;
  <a href="#commands">Commands</a> &bull;
  <a href="#for-ai-agents">For AI Agents</a> &bull;
  <a href="#ci--cd">CI / CD</a>
</p>

---

IntentFlow keeps your project's **why** alongside your code's **what**. It creates a `.intentflow/` directory that stores vision, architecture, timeline, current state, known issues, and per-file intent documents — all version-controlled alongside your source code.

Both humans and AI agents can read and write these documents, creating a shared understanding of project intent that persists across sessions, team members, and tooling changes.

## Installation

### Homebrew (macOS)

```sh
brew tap rabin-a/tap
brew install intentflow
```

### Debian / Ubuntu (.deb)

```sh
# Download the .deb for your architecture from the latest release
curl -LO https://github.com/rabin-a/intentflow/releases/latest/download/intentflow_0.2.0-1_amd64.deb
sudo dpkg -i intentflow_0.2.0-1_amd64.deb
```

### Fedora / RHEL (.rpm)

```sh
# Download the .rpm for your architecture from the latest release
curl -LO https://github.com/rabin-a/intentflow/releases/latest/download/intentflow-0.2.0-1.x86_64.rpm
sudo rpm -i intentflow-0.2.0-1.x86_64.rpm
```

### From source (requires Rust)

```sh
cargo install --path .
```

### From release binaries

Download the latest binary for your platform from [Releases](../../releases) and add it to your `PATH`.

## Quick Start

```sh
# Initialize in any git repository
cd your-project
intentflow init

# Fill in the templates
# .intentflow/vision.md        — what and why
# .intentflow/architecture.md  — how it's built
# .intentflow/current-state.md — where things stand
# .intentflow/timeline.md      — what changed and when
# .intentflow/known-issues.md  — bugs, debt, workarounds

# Load all context (for pasting into AI agents)
intentflow load

# Check project status at a glance
intentflow status
```

## Commands

### Human-friendly

| Command | Description |
|---------|-------------|
| `intentflow init` | Create `.intentflow/` with template files |
| `intentflow status` | Print current state + recent timeline entries |
| `intentflow explain <file>` | Show file-intent document (with colors) |
| `intentflow load` | Output all docs as structured context |
| `intentflow update timeline` | Add a structured timeline entry (interactive) |
| `intentflow hook install` | Install git pre-commit hook |
| `intentflow hook uninstall` | Remove git pre-commit hook |
| `intentflow validate` | Check `.intentflow/` structure and content |
| `intentflow skill install` | Install skill into AI agent config files |
| `intentflow skill uninstall` | Remove skill from AI agent config files |
| `intentflow scan` | Generate file-intent stubs for all source files |

### Machine-friendly (for AI agents)

| Command | Description |
|---------|-------------|
| `intentflow get-intent <file>` | Read file intent — raw stdout |
| `intentflow set-intent <file> "<text>"` | Create/overwrite file intent |
| `intentflow get-vision` | Print vision.md — raw stdout |
| `intentflow update-vision "<text>"` | Append to vision.md |
| `intentflow get-architecture` | Print architecture.md — raw stdout |
| `intentflow update-architecture "<text>"` | Append to architecture.md |
| `intentflow append-timeline "<entry>"` | Quick timeline entry (auto-dated) |

Machine-friendly commands output raw content to stdout with no colors or decoration. Write confirmations go to stderr only.

## For AI Agents

IntentFlow is designed to work as a **shared memory layer** between humans and AI agents.

### Loading context

```sh
# Markdown with XML tags (default) — great for system prompts
intentflow load

# Structured JSON — great for programmatic access
intentflow load --format json
```

### Agent workflow

```sh
# 1. Read project context
intentflow load

# 2. Understand a specific file before modifying it
intentflow get-intent src/main.rs

# 3. Document new files you create
intentflow set-intent src/new_module.rs "Handles user authentication via JWT tokens"

# 4. Record what you changed
intentflow append-timeline "Added JWT authentication module"
```

See [`SKILL.md`](SKILL.md) for the complete agent skill guide.

## Project Structure

```
.intentflow/
  vision.md              # What and why
  architecture.md        # How it's built
  current-state.md       # Where things stand now
  timeline.md            # What changed and when
  known-issues.md        # Bugs, debt, workarounds
  config.json            # IntentFlow configuration
  file-intents/          # Per-file intent documents
    src--main.rs.md
    src--commands--init.rs.md
    ...
```

File paths are encoded as flat filenames — `src/main.rs` becomes `src--main.rs.md`. You don't need to know this; just use `get-intent` and `set-intent` with normal paths.

## CI / CD

### Timeline check (GitHub Action)

IntentFlow ships with a GitHub Action that checks whether `timeline.md` was updated in a PR:

```yaml
# .github/workflows/intentflow.yml
name: IntentFlow Check
on: [pull_request]

jobs:
  check:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
        with:
          fetch-depth: 0
      - uses: ./github-action
        with:
          require-timeline: warn  # or 'fail' to block PRs
```

### Pre-commit hook

```sh
intentflow hook install
```

The hook reminds you to update the timeline when committing. It's non-blocking — bypass with `git commit --no-verify`.

### Release management

Releases are automated via GitHub Actions. To create a release:

```sh
git tag v0.1.0
git push origin v0.1.0
```

This triggers cross-platform builds (Linux x86_64, Linux ARM64, Linux musl, macOS x86_64, macOS ARM64) and creates a GitHub Release with binaries and checksums.

## License

MIT
# intentflow
