# Competitive Analysis

Research notes for ProcNest. This is a product and UX comparison, not a claim that every tool is currently maintained or that every reported issue remains open. GitHub issues are user reports and development history; some reports were subsequently addressed by maintainers.

## Summary

The basic problem of identifying a process by port is already well served. ProcNest should not compete by building yet another port-killer.

The opportunity is to build a **developer environment manager** focused on reliable attribution and safe lifecycle management:

- explain why a process is running and which project it likely belongs to;
- distinguish ProcNest-managed processes from processes merely discovered on the machine;
- represent project/service groups without confusing them with OS process trees;
- diagnose stale state and port conflicts using live system state;
- make destructive actions conservative, scoped, and explainable.

## Projects reviewed

### 1. PortKiller

Repository: [productdevbook/port-killer](https://github.com/productdevbook/port-killer)

**Useful ideas**
- Fast discovery of listening TCP ports and owning processes.
- Search, refresh, favorites, watched ports, and categories.
- Cross-platform desktop workflow.
- Support for adjacent development workflows such as Kubernetes port forwarding and Cloudflare tunnels.

**Reported pain points and lessons**
- [Issue #131](https://github.com/productdevbook/port-killer/issues/131) documented a dangerous cleanup behavior that could kill Cloudflare quick tunnels not started by PortKiller. The maintainers later changed the approach to track owned process IDs and start times. **Lesson:** never use broad process-name matching for cleanup; track exact process identity and ownership.
- [Issue #75](https://github.com/productdevbook/port-killer/issues/75) reported substantial memory growth during long sessions. The discussion identified retained handlers/records as areas to investigate, with later fixes reported. **Lesson:** live process monitoring needs long-running memory and handle tests.
- [Issue #87](https://github.com/productdevbook/port-killer/issues/87) raised the distinction between stopping a listener and existing established connections. **Lesson:** stopping a listening process does not mean every related connection disappears immediately.
- [Issue #85](https://github.com/productdevbook/port-killer/issues/85) requested grouping multiple servers from the same project. **Lesson:** developers think in projects, not isolated port numbers.
- [Issue #63](https://github.com/productdevbook/port-killer/issues/63) requested less system-process noise; [#107](https://github.com/productdevbook/port-killer/issues/107) and [#80](https://github.com/productdevbook/port-killer/issues/80) cover custom names/notes. **Lesson:** provide user curation and useful filtering without hiding important diagnostics.

**ProcNest response**
Adopt fast discovery, filtering, favorites, custom labels, and project-level grouping. Make ownership provenance explicit and keep external processes separate from app-managed processes.

### 2. PortPilot

Repository: [m4cd4r4/PortPilot](https://github.com/m4cd4r4/PortPilot)

**Useful ideas**
- Manages local app servers and browser workflows, not only port inspection.
- Run/crash history and visibility into app lifecycle.
- MCP/AI-agent integration direction.

**Reported pain points and lessons**
- [Issue #239](https://github.com/m4cd4r4/PortPilot/issues/239) describes stale or externally started servers that appeared in the interface but could not be stopped because the app lacked a reliable start record; attribution based on port matching could also be misleading. **Lesson:** discovery and management are different capabilities.
- [Issue #238](https://github.com/m4cd4r4/PortPilot/issues/238) reports stale runtime state that remained labeled as crashed, creating disagreement between UI and current state. **Lesson:** reconcile persisted history against live operating-system state.
- [Issue #236](https://github.com/m4cd4r4/PortPilot/issues/236) reports history storing a configured preferred port rather than the actual port used by the process. **Lesson:** record observed runtime facts, not only configuration.

**ProcNest response**
Maintain a clear lifecycle model: configured, starting, running, exited, crashed, stale, and externally discovered must not be conflated. Record actual observed ports and process identities.

### 3. portkit

Repository: [chushijack/portkit](https://github.com/chushijack/portkit)

**Useful ideas**
- Cross-platform Tauri/Vue application.
- TCP/UDP visibility, process details, graceful and force stop.
- Awareness of controller types such as Docker, launchd, and supervisors.
- Live monitoring, favorites, and history.

**ProcNest response**
Learn from the broad process-control surface, but prefer controller-aware actions over terminating a child process behind a service manager's back. Keep the first release smaller and prove process attribution before expanding integrations.

### 4. portiye

Repository: [mustafasavul/portiye](https://github.com/mustafasavul/portiye)

**Useful ideas**
- Cross-platform Tauri application.
- Process owner and project-directory context.
- Process-tree awareness, stopping child processes, risk prompts, and history.
- Integrations aimed at common development tools and local services.

**ProcNest response**
Adopt project context, tree inspection, and clear risk explanations. Treat process-tree termination as a separate and potentially dangerous action: a child process is not automatically disposable just because its parent was started by a development tool.

### 5. portview

Repository: [Mapika/portview](https://github.com/Mapika/portview)

**Useful ideas**
- Rust CLI/TUI approach.
- TCP/UDP inspection, Docker and SSH-related workflows, MCP server direction.
- Diagnostic/doctor functionality.
- Attention to keyboard interaction and terminal layout.

**Reported pain points and lessons**
- [Issue #65](https://github.com/Mapika/portview/issues/65) reports a service-exposure detection gap for services hosted inside JVM or BEAM processes. **Lesson:** process-name heuristics are incomplete; diagnostic claims need evidence and should report uncertainty.
- [Issue #14](https://github.com/Mapika/portview/issues/14) reflects keyboard usability and labeling concerns. **Lesson:** keyboard-first workflows still need discoverable controls and clear labels.
- [Issues #1](https://github.com/Mapika/portview/issues/1) and [#2](https://github.com/Mapika/portview/issues/2) document terminal-width and watch-mode flicker concerns. **Lesson:** continuous monitoring requires deliberate rendering and resize tests.

**ProcNest response**
Use Rust for the core, treat runtime/service detection as evidence-based heuristics, and test refresh behavior under resize, high process counts, and long sessions.

---

## Feature comparison

This table is a high-level reading of repository documentation and reviewed implementation surfaces, not a complete benchmark.

| Capability | PortKiller | PortPilot | portkit | portiye | portview | ProcNest direction |
|---|---|---|---|---|---|---|
| Port/process inspection | Core | Yes | Yes | Yes | Core | Core foundation |
| Project context | Partial / requested grouping | App-centric | Limited by integrations | Yes | Diagnostic focus | Evidence-backed attribution |
| Process tree | Process control | Lifecycle context | Process control | Explicit | CLI diagnostics | Separate from project groups |
| Safe ownership tracking | Improved after reported issue | Important limitation reported | Controller awareness | Risk prompts | Diagnostic focus | Non-negotiable design rule |
| Stale-state handling | Monitoring concerns | Reported state mismatch | History/monitoring | History | Watch mode | Live-state reconciliation |
| Docker / advanced integrations | Some | App workflow | Yes | Some | Yes | Later milestone |
| Long-running stability | Reported memory issue | State consistency issues | To validate | To validate | TUI refresh concerns | Automated soak tests |

## Product gaps ProcNest should target

1. **Provenance, not guesswork.** Every process should have an origin classification and visible evidence. A PID, port, or executable name alone is not proof that ProcNest owns it.
2. **Project model, not just process list.** A project may run multiple servers and child processes; project membership and OS process ancestry are different relationships.
3. **Correct lifecycle state.** Live OS state, configured intent, and historical records must be separate sources of truth.
4. **Safe actions.** Prefer graceful stop for app-managed processes; require explicit, informed intent for external or high-risk processes.
5. **Trustworthy diagnostics.** A detection system should say "unknown" rather than confidently mislabel a runtime it cannot identify.
6. **Stability over feature count.** Long-running memory tests, PID-reuse tests, race-condition tests, and permission tests should be part of the product, not cleanup after launch.

## What not to copy

- Broad cleanup by process name or command-line substring.
- Assuming that a process listening on a configured port is the server ProcNest started.
- Treating a project group as equivalent to a process tree.
- Persisting stale UI status without checking the operating system.
- Adding integrations before the core inventory and ownership model are reliable.

## Research caveats

- GitHub issues are evidence of reported user pain, not proof that a bug remains present today.
- Some PortKiller reports were followed by fixes; the useful lesson is the failure mode and the resulting design improvement.
- This review is qualitative. ProcNest should run hands-on tests against current releases before making performance or feature superiority claims.
