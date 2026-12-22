# ProcNest

**Your local development processes, finally organized.**

ProcNest is a local-first developer environment manager. It helps developers inspect what is running on their machine, discover which process owns a local port, and begin mapping services to the projects and tools behind them.

> **Project status: early prototype.** A Windows desktop application and read-only process/socket inventory are now implemented. Attribution, project grouping, process management and cross-platform support remain planned work.

## Why ProcNest?

A port number tells you where a service is listening. It rarely tells you the whole story.

When a development environment gets messy, developers need to answer:

- Which process is listening on this port?
- Which project or tool started it?
- Is it part of a larger process tree or service group?
- Is it safe to stop, and what else would be affected?
- Is this a stale record, an orphaned process, or a server started outside ProcNest?

ProcNest is being designed around those questions, rather than around a single "kill process" button.

## Current prototype

- [x] Tauri 2 desktop shell with React and TypeScript.
- [x] Rust process inventory: PID, name, executable path, parent PID, start time, memory and CPU sample.
- [x] TCP listener and bound UDP endpoint inventory.
- [x] Socket-to-PID association where the operating system exposes it.
- [x] Overview, process inventory and socket inventory views.
- [x] Search, protocol filter, process inspector and periodic refresh.
- [ ] Interactive process tree and stronger process identity receipts.
- [ ] Project-root detection, service groups and attribution evidence.
- [ ] Conflict diagnosis and orphan-state reconciliation.
- [ ] Safe lifecycle controls for processes started and tracked by ProcNest.

The project starts with **Windows** and a **Rust-based core**. Linux and macOS are later platform goals, not MVP promises.

## Project documents

- [Roadmap](ROADMAP.md) — milestones, scope and acceptance criteria.
- [Competitive analysis](docs/COMPETITIVE_ANALYSIS.md) — tools reviewed, useful patterns, reported pain points and product gaps.
- [Safety model](docs/SAFETY_MODEL.md) — identity, ownership, destructive-action and data-minimization rules.
- [Architecture](docs/architecture.md) — current data flow and planned module boundaries.
- [Competitive landscape & product audit (2026-12-23)](docs/competitive-landscape-2026-12-23.md) — catalogue of 100 related tools, source/UI review, gaps and proposed differentiation.
- [Contributing](CONTRIBUTING.md) — development and contribution guidelines.
- [Security policy](SECURITY.md) — responsible vulnerability reporting.

## Development

### Requirements

- Windows 10/11 (first development target).
- Rust stable toolchain.
- Node.js and npm.
- Microsoft C++ Build Tools.
- WebView2 Runtime.

### Run locally

```powershell
npm install
npm run tauri dev
```

Build a production bundle:

```powershell
npm run build
npm run tauri build
```

Run Rust checks:

```powershell
cd src-tauri
cargo fmt --check
cargo check
cargo test
```

Process and socket data is collected locally and is not sent to a remote service. The current prototype is read-only and does not terminate processes.

## Principles

1. **Explain before acting.** Show what was detected and why ProcNest believes it belongs to a project.
2. **Be honest about uncertainty.** Heuristics are guesses, not facts.
3. **Prefer safe defaults.** Inspection is read-only; destructive actions require explicit intent.
4. **Local-first.** Process information stays on the machine unless a future feature explicitly says otherwise.
5. **Small, testable milestones.** Reliable discovery comes before clever automation.

## License

No license has been selected yet. Until one is added, all rights are reserved by the copyright holder. Do not assume the code is available for reuse.
