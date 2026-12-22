# ProcNest

**Your local development processes, finally organized.**

ProcNest is a planned, local-first developer environment manager. It aims to help developers understand what is running on their machine, which project a service belongs to, why a port is occupied, and what can be safely done about it.

> **Project status: early development / specification.** This repository currently contains product documentation. The application is not implemented yet; roadmap items are plans, not shipped features.

## Why ProcNest?

A port number tells you where a service is listening. It rarely tells you the whole story.

When a development environment gets messy, developers need to answer:

- Which process is listening on this port?
- Which project or tool started it?
- Is it part of a larger process tree or service group?
- Is it safe to stop, and what else would be affected?
- Is this a stale record, an orphaned process, or a server started outside ProcNest?

ProcNest is being designed around those questions, rather than around a single "kill process" button.

## Product direction

The initial target is **Windows**, with a **Rust-based core**. The first milestone will focus on reliable process and network-socket discovery before adding process control or a graphical interface. Linux support is a later goal, not an MVP promise.

Planned capabilities:

- **Process and port inspection** — map TCP/UDP listeners to process details.
- **Process relationships** — inspect parent/child trees and related services.
- **Project detection** — associate processes with likely project folders, showing the evidence and confidence behind each guess.
- **Service groups** — group multiple development servers belonging to the same project.
- **Conflict diagnosis** — explain why a port is occupied and suggest safe next steps.
- **Orphan detection** — distinguish live external processes from stale ProcNest records.
- **Safe lifecycle control** — prefer graceful shutdown and restrict automated actions to processes ProcNest can reliably identify as its own.

## Safety is a core feature

A matching process name or port number is never proof of ownership. ProcNest must identify processes using more than a PID, distinguish discovered processes from managed processes, preview destructive actions, and never use broad name-based termination.

See [SAFETY_MODEL.md](docs/SAFETY_MODEL.md).

## Project documents

- [Roadmap](ROADMAP.md) — milestones, scope, and acceptance criteria.
- [Competitive analysis](docs/COMPETITIVE_ANALYSIS.md) — tools reviewed, useful patterns, reported pain points, and product gaps.
- [Safety model](docs/SAFETY_MODEL.md) — identity, ownership, destructive-action, and data-minimization rules.
- [Contributing](CONTRIBUTING.md) — how to help while the project is in its specification stage.

## Principles

1. **Explain before acting.** Show what was detected and why ProcNest believes it belongs to a project.
2. **Be honest about uncertainty.** Heuristics are guesses, not facts.
3. **Prefer safe defaults.** Inspection is read-only; destructive actions require explicit intent.
4. **Local-first.** Process information stays on the machine unless a future feature explicitly says otherwise.
5. **Small, testable milestones.** Reliable discovery comes before clever automation.

## License

No license has been selected yet. Until one is added, all rights are reserved by the copyright holder. Do not assume the code is available for reuse.
