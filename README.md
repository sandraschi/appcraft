# AppCraft

![License: MIT OR Apache-2.0](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue.svg)
![Rust 1.90+](https://img.shields.io/badge/rust-1.90%2B-orange?logo=rust)
![MCP stdio](https://img.shields.io/badge/MCP-stdio-purple)
![ArtCraft harness](https://img.shields.io/badge/ArtCraft-harness-green)

**AppCraft** is the autonomous stigmergic application factory for the sandraschi fleet. It synthesizes local-first, zero-runtime-tax native desktop and web applications from structured domain blueprints (powered by **DatabaseCraft**).

## Install

Tell Claude, Cursor, Antigravity, or OpenCode: **Install appcraft from github sandraschi.**

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File scripts\install-craft.ps1
```

Installs the Windows app and the CLI (Start Menu shortcut, CLI on the user PATH). `-RegisterClients` also registers the MCP exe with the IDEs that are installed. `-Clients cursor,claude-desktop` limits that list. `-Mcpb` installs the Claude Desktop extension bundle.

## Key Architecture
- **Stigmergic Coordination**: Decentralized environment-mediated task routing (`_stigmergy_ledger`).
- **Zero-Runtime-Tax**: Standalone single-binary `.exe` packaging with embedded SQLite B-Tree transactional storage.
- **Universal 3-Tier ArtCraft Standard**:
  - `crates/appcraft-core`: Universal Command Bus (`Command::dispatch`).
  - `crates/appcraft-templates`: Starter stacks: Desktop egui works; FastAPI React and Axum Webview are planned.
  - `crates/appcraft-mcp`: Hand-rolled line-delimited MCP stdio server + CLI (`appcraft-cli`).
  - `crates/appcraft-app`: Native immediate-mode Studio IDE (`appcraft`).

## Status

| Feature | Status |
|---|---|
| Create a desktop app from a database blueprint: source code, SQLite file, small web portal | Implemented |
| Ten blueprints, with sample records if you want them | Implemented |
| Build the created app into an `.exe` (needs Rust's `cargo` on the PC) | Implemented |
| Command line and MCP server | Implemented |
| Editing records in the created app (it only shows them) | Planned |
| Templates FastAPI + React and Axum Webview | Planned |

The window saves created apps in the folder `AppCraft` in your user folder.
The portal of a created app is a demo without sign-in: do not put real personal data in it.

**Non-goals:** factory generates files, doesn't host a platform; no second
template before the first compiles.

## Lineage - the Storytold craft-app pattern

Storytold ArtCraft ([storytold/artcraft](https://github.com/storytold/artcraft) - "the IDE for artists") was the starting point. The 16 craft apps in the Storytold stable each ship one binary that is both the human CLI and the agent MCP server (stdio), headless-first, with `run.json` + report artifacts. That modus operandi and harness is what this repo implements; the code here is independent, the pattern is shared.
