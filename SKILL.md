# IntentFlow — Agent Skill Guide

IntentFlow is a shared memory layer for project intent. It stores vision, architecture, timeline, current state, known issues, and per-file intent documents in `.intentflow/` at the project root.

## Installation

```sh
brew tap rabin-a/tap
brew install intentflow
```

Or download binaries from [Releases](https://github.com/rabin-a/intentflow/releases).

## When to use

- **Before writing code:** Read the project intent to understand purpose, architecture, and constraints.
- **After making changes:** Record what changed and why in the timeline and update file intents.
- **When creating files:** Set intent for new files so future agents and humans understand their purpose.
- **When reviewing code:** Check file intents to understand design decisions.

## Commands

### Read commands (raw stdout, no decoration — safe to pipe/parse)

```sh
# Read project vision
intentflow get-vision

# Read architecture overview
intentflow get-architecture

# Read a file's intent document (fuzzy-matched)
intentflow get-intent src/main.rs
intentflow get-intent main        # fuzzy match works

# Load all context at once (for system prompts)
intentflow load                   # markdown with XML tags
intentflow load --format json     # structured JSON
```

### Write commands (confirmations to stderr only)

```sh
# Set or overwrite a file's intent
intentflow set-intent src/main.rs "CLI entry point. Parses arguments via clap and dispatches to command modules."

# Append to vision document
intentflow update-vision "## New principle\n\nKeep CLI output machine-friendly for agent consumption."

# Append to architecture document
intentflow update-architecture "## Caching layer\n\nAdded Redis-backed cache for API responses."

# Quick timeline entry (auto-dated, auto-authored from git config)
intentflow append-timeline "Added agent-friendly CLI commands for get/set operations"

# Structured timeline entry (interactive if flags omitted)
intentflow update timeline -c "Added caching" -r "API latency" -i "Response times"
```

### Other commands

```sh
# Initialize intentflow in a project
intentflow init

# Check project status (current state + recent timeline)
intentflow status

# Explain a file (human-friendly, with colors)
intentflow explain src/main.rs

# Validate .intentflow/ structure
intentflow validate

# Git hook management
intentflow hook install
intentflow hook uninstall

# Install skill into AI agent config files (CLAUDE.md, .cursorrules, etc.)
intentflow skill install
intentflow skill install --only claude   # only a specific tool
intentflow skill uninstall

# Scan project and generate file-intent stubs for all source files
intentflow scan
intentflow scan --ext rs,ts,py           # only specific extensions
intentflow scan --force                  # overwrite existing stubs
intentflow scan src/                     # scan specific paths
```

## Typical agent workflow

1. **Start of session:** Run `intentflow load` to get full project context.
2. **Before modifying a file:** Run `intentflow get-intent <file>` to understand its purpose and constraints.
3. **After creating a file:** Run `intentflow set-intent <file> "<purpose>"` to document it.
4. **After completing a task:** Run `intentflow append-timeline "<what you did>"` to record the change.
5. **Periodically:** Run `intentflow validate` to ensure documents are well-formed.

## Output conventions

- `get-*` commands print raw content to stdout (no colors, no decoration)
- `set-*`, `update-*`, `append-*` commands print confirmations to stderr only
- `validate` prints results to stdout; exits with code 1 on errors
- `explain` is the human-friendly version of `get-intent` (adds colors)

## File-intent naming

File paths are encoded as flat filenames in `.intentflow/file-intents/`:
- `src/main.rs` becomes `src--main.rs.md`
- `src/commands/init.rs` becomes `src--commands--init.rs.md`

You don't need to know this — just use `get-intent` and `set-intent` with normal file paths.
