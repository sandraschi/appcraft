# AppCraft Help

AppCraft is an application factory: it takes a domain blueprint from DatabaseCraft, creates the
tables and the follow-up tasks, writes a starter app into a folder, and builds it with `cargo`.
Today the desktop template writes a read-only viewer over the app's SQLite file.

## Get Started

### First steps

1. **Start the Studio** with `start.bat` (or `cargo run -p appcraft-app`).
2. **List the blueprints** (`appcraft-cli blueprints`) and the templates (`appcraft-cli
   templates`).
3. **Initialise an app** into a folder:
   `appcraft-cli init mylocalapp --template desktop_egui --blueprint small_business --out-dir mylocalapp-generated`.
4. **Read the stigmergy ledger**: the tasks the factory left for follow-up work.
5. **Compile it**: `appcraft-cli compile mylocalapp --out-dir mylocalapp-generated`; this runs a real `cargo build` in the
   folder.

## Functions

- **Blueprint intake** from DatabaseCraft.
- **Init**: tables, seed data and ledger tasks; with `--out-dir`, the app's files.
- **Templates**: starter stacks (desktop egui, FastAPI with React, Axum with a web view).
- **Compile**: `cargo build` of an emitted app, with exit code and the last lines of output.
- **Stigmergy ledger**: follow-up work coordinated through a shared table instead of direct
  agent calls; claim tasks by type and agent.
- **Studio** window with Blueprints, Stigmergy Ledger, Compiler and Router pages.

## Usage (GUI, CLI & MCP)

### In the window

Initialise an app, then press Compile; the status line says how long the build took and where
the app is.

### CLI

```powershell
appcraft-cli status
appcraft-cli templates
appcraft-cli init mylocalapp --out-dir mylocalapp-generated
appcraft-cli stigmergy --summary
appcraft-cli compile mylocalapp --out-dir mylocalapp-generated
```

`appcraft-cli <command> --help` shows each command's options.

### MCP

The MCP server in `appcraft-mcp` serves `app_status`, `app_list_templates`,
`app_list_blueprints`, `app_init`, `app_stigmergy_summary` and `app_compile`.

## Tips & Tricks

- Pass the same `--out-dir` to Init and Compile; without it there is nothing to compile.
- Start from a DatabaseCraft blueprint that already has its tables right.
- Read the ledger after Init; it is the to-do list for the app.
- Run the generated app's own `start.bat` after a successful build.
- Logs go to stderr; stdout of the MCP server is pure JSON-RPC.

## Common Pitfalls & Safety

- **Compile refuses to run without an emitted folder** rather than pretending to build.
- **A build can take long**; it stops after 20 minutes.
- **Generated code runs on your machine**; read it before you run it, like any generated code.
- **The build needs `../databasecraft`** as a sibling checkout.
- **The README status (2026-12-08) is older than the code**: it still calls templates empty and
  compile a stub.
- **Not a hosting platform**: the factory only writes and builds files.

## Planned Extensions

From the README and `docs/TIERED_PLAN.md` (as of 2026-12-13):

- A golden-tree test of the generated desktop app, and a first named app (`bohr-ordination`) with
  a smoke check.
- The full eight-menu bar, the five-dialog Help suite, a glyph check, `--smoke` parity and an
  installer.

## Other Crafts

- **DatabaseCraft** provides the blueprints and the storage.
- No other craft exchanges data with AppCraft (as of 2026-12-13).
