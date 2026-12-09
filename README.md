# SEELE

[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](./LICENSE)
[![Release](https://img.shields.io/github/v/release/orlando-vazquez-career/seele?include_prereleases&label=release)](https://github.com/orlando-vazquez-career/seele/releases)
[![CI](https://github.com/orlando-vazquez-career/seele/actions/workflows/ci.yml/badge.svg)](https://github.com/orlando-vazquez-career/seele/actions/workflows/ci.yml)
[![Rust](https://img.shields.io/badge/rust-1.85%2B-orange?logo=rust)](./rust-toolchain.toml)

> *Super stellatum firmamentum iudicat Deus, sicut nos iudicamus.*
> Sobre el firmamento estrellado juzga Dios, como nosotros juzgamos.

A local-first memory engine for AI agents — Rust + SQLite + FTS5 +
sqlite-vec + ONNX embeddings + hybrid search via Reciprocal Rank
Fusion. One binary, three transports: CLI, MCP stdio, HTTP REST.

**Status: v0.2.0** — adds a static web frontend (Astro) and a
chat-with-DB backend (`seele-chat`) on top of the v0.1.0 engine — built
under AEGIS (backend) and LUMEN (frontend). See
[`CHANGELOG.md`](./CHANGELOG.md) for what's in this version and
[`docs/aegis/devlogs/`](./docs/aegis/devlogs/) for the sprint-by-sprint
trail.

---

## Quick start

```bash
# Install (Linux/macOS — see docs/INSTALLATION.md for other paths)
curl -fsSL https://raw.githubusercontent.com/orlando-vazquez-career/seele/main/scripts/install.sh | bash

# Save something
seele save "WAL is faster than DELETE for crash recovery" \
  "Postgres uses WAL by default since 9.1." --project notes

# Search it back (hybrid FTS + vec)
seele search "crash recovery" --project notes

# Wire SEELE into Claude Code (also: cursor, windsurf, kimi-code, antigravity, codex)
seele setup --agent claude-code

# Or run as MCP server directly
seele mcp
```

## Architecture at a glance

```mermaid
flowchart LR
    subgraph Surfaces["4 surfaces, one core"]
        CLI["CLI --json<br/>envelope ok/data/warnings"]
        MCP["MCP stdio<br/>19 seele_* tools"]
        HTTP["HTTP REST<br/>OpenAPI 3.1"]
        TUI["TUI ratatui"]
    end
    SVC["SeeleService<br/>(zero LLM in the core)"]
    CLI --> SVC
    MCP --> SVC
    HTTP --> SVC
    TUI --> SVC

    subgraph Write["save"]
        direction LR
        S1["strip &lt;private&gt;"] --> S2["normalized<br/>hash"] --> S3["topic-key upsert /<br/>24h dedup / insert"] --> S4["FTS5 triggers +<br/>vec0 + embeddings_meta"]
    end
    subgraph Read["search"]
        direction LR
        F1["FTS5 strict phrase"] --> RRF["RRF k=60"]
        F2["FTS5 bag-of-words<br/>(paraphrase rescue)"] --> RRF
        F3["vec0 KNN<br/>(local ONNX)"] --> RRF
        RRF --> H["hits + near-dups<br/>+ --explain trace"]
    end
    SVC --> Write
    SVC --> Read
```

How SEELE compares to ENGRAM and GRAIL — honestly, with reproducible
numbers: [`docs/COMPARISON.md`](./docs/COMPARISON.md).

## What you get

- **`seele save / search / show / list / delete / restore / link /
  stats / projects / doctor`** — 19-subcommand CLI against a local
  SQLite database. Privacy stripping (`<private>...</private>`),
  topic-key upserts, 24h normalized-hash dedup, soft delete + restore.
  See [`crates/seele-cli/`](./crates/seele-cli/).
- **MCP stdio server** — 19 tools under the `seele_*` namespace (or
  `mnema_*` for ENGRAM/MNEMA compat). One `seele mcp` invocation per
  agent. See [`docs/AGENT-SETUP.md`](./docs/AGENT-SETUP.md).
- **HTTP REST API** — 18 paths / 22 operations + OpenAPI 3.1 + Swagger
  UI at `/docs`. Bearer auth, optional legacy ENGRAM route aliases,
  and an exact CORS allowlist: pass each browser origin with
  `--cors-allow http://host:port`. Wildcards are rejected and a bad
  value aborts startup. With no `--cors-allow`, no origin is allowed.
  See [`crates/seele-http/`](./crates/seele-http/).
- **TUI** — `seele tui` opens a ratatui interface with 5 panes
  (Home/Browse/Search/Detail/Stats), vi-style keymap.
- **Multi-machine sync** — `seele sync export → import` ships
  observations between machines as a single git-friendly gzipped JSON
  chunk. Idempotent via SHA-256 chunk id + per-target ledger.
- **Graph export (optional Graphify hand-off)** — `seele graph export`
  writes the memory graph (observations, typed links, judged/pending
  relations, project/type hubs) as a Graphify `graph.json`;
  `--run-graphify` clusters and reports with the `graphify` CLI when
  one is found (`--graphify-bin` > `$GRAPHIFY_BIN` > PATH) and degrades
  to a warning when it is not. No LLM, no new dependency. See
  [`docs/GRAPHIFY.md`](./docs/GRAPHIFY.md).
- **ENGRAM migration** — `seele import from-engram <path>` ports an
  existing ENGRAM/MNEMA SQLite DB in one shot, preserving ULIDs and
  mapping `linked_to[]` to first-class links. See
  [`docs/ENGRAM-MIGRATION.md`](./docs/ENGRAM-MIGRATION.md).

## Install

Three paths, pick whichever fits:

- **Install scripts** (recommended): `curl … install.sh | bash` on
  Linux/macOS, `irm … install.ps1 | iex` on Windows. SHA256-verified
  pre-built binary.
- **`cargo install`**: `cargo install --git
  https://github.com/orlando-vazquez-career/seele.git --locked
  seele-cli`. Compiles from source.
- **Build from source**: clone + `cargo build --release -p seele-cli`.

Full matrix + cache locations + ONNX fallback notes in
[`docs/INSTALLATION.md`](./docs/INSTALLATION.md).

## On the name

"Seele" is the German word for "soul" or "spirit". It is a common
word, not a trademark we claim and not a reference to any specific
franchise. We chose it because the metaphor — memory as what
constitutes the soul of an agent — captures what this engine is for.

## Inspiration

SEELE is a clean-room Rust reimplementation inspired by
[ENGRAM](https://github.com/Gentleman-Programming/engram) by
[Gentleman-Programming](https://github.com/Gentleman-Programming).
ENGRAM proved that local-first memory engines for AI agents are
viable and demonstrated many of the patterns SEELE adopts: session
lifecycle, project detection, topic-key upserts, memory relations
with judgment, git sync chunks, privacy stripping,
MCP-as-primary-transport.

ENGRAM is licensed MIT (Copyright Gentleman-Programming). SEELE is
also MIT (Copyright DevZen SpA). Sibling tools in the same niche
with different stacks (Go vs Rust) and a different retrieval bet
(FTS+LLM-judge vs FTS+embeddings+RRF).

If SEELE is useful, please also try ENGRAM — the broader ecosystem
benefits from multiple options. See [`CREDITS.md`](./CREDITS.md) for
full attribution.

## Docs

- [`docs/INSTALLATION.md`](./docs/INSTALLATION.md) — install matrix,
  cache locations, troubleshooting.
- [`docs/AGENT-SETUP.md`](./docs/AGENT-SETUP.md) — wiring SEELE into
  Claude Code, Cursor, Windsurf.
- [`docs/ENGRAM-MIGRATION.md`](./docs/ENGRAM-MIGRATION.md) — porting
  an existing ENGRAM/MNEMA database.
- [`docs/GRAPHIFY.md`](./docs/GRAPHIFY.md) — `seele graph export` and
  the optional Graphify hand-off (ADR-17).
- [`docs/CONVENTIONS.md`](./docs/CONVENTIONS.md) — how this repo refers
  to sibling repos, external docs and optional tools (no machine paths).
- [`docs/INDEX.md`](./docs/INDEX.md) — full doc map, devlogs, ADRs.
- [`CLAUDE.md`](./CLAUDE.md) — operating rules for Claude Code when
  working in this repo.
- [`genesis/plans/`](./genesis/plans/) — strategy, 13 ADRs, 5 sprint
  plans. Closed plans live in [`executed/`](./genesis/plans/executed/).

## Support / Apoyar

SEELE is built and maintained by one developer
([Orlando Nahuel Vazquez Gonzalez](https://github.com/orlando-vazquez-career))
under DevZen SpA. If it saves you time or you want to see it grow,
here are the ways to help:

### Star + share

The cheapest and most useful: star the repo, share it where AI-agent
folks hang out, open issues with feedback. Visibility brings
contributors and contributors make the tool better for everyone.

### Hire / consult

If your team uses SEELE in production and needs help wiring it in,
extending it, or running a private fork: hiring me is the most
direct way to ensure the feature you need ships sooner.

→ Open a [Discussion](https://github.com/orlando-vazquez-career/seele/discussions)
or email through the GitHub profile.

## License

[MIT](./LICENSE) — Copyright (c) 2026 DevZen SpA.
