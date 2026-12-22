# Competitive Landscape & Product Audit — 2026-12-23

This is a product and implementation review for ProcNest. It records a catalogue of 100 related tools, a deeper source/UI review of the most relevant competitors, and the changes suggested by that research.

## Scope and method

- **100 tools/products catalogued** across three groups: direct port/local-process tools, general process/system monitors, and adjacent local-development/service/container managers.
- **Source-level review:** representative open-source projects were inspected beyond their README files. This included Rust/Go/TypeScript/Python code for scanning, PID attribution, project discovery, process trees, controller detection, lifecycle control, UI state, and tests.
- **UI review:** public screenshots, feature galleries, and live product demos were reviewed for PortPilot, PortKit, Porthole, Mission Center, Canopy, RunHQ, PortTraceX, WhoUseMyPort, and other listed products.
- **Feedback review:** public GitHub issue history and community discussions were checked where available. Several young projects have little public issue traffic, so missing issue reports must not be interpreted as proof of quality.
- **Important scope note:** this is not a full code audit of all 100 products. The catalogue is a landscape map; the source-level review is intentionally concentrated on the closest and most informative examples.

## 1. The 100-product landscape

These groups are deliberately not presented as 100 identical competitors. The first group is closest to ProcNest; the other two provide important UX, systems, and workflow patterns.

### A. Port, socket, and local process tools (39)

| # | Product | What it is useful for comparing |
|---:|---|---|
| 1 | [OpenEnd](https://github.com/SymphonyW/OpenEnd) | Windows developer dashboard: processes, ports, projects, traffic, cleanup, logs |
| 2 | [PortPilot](https://github.com/m4cd4r4/PortPilot) | App registry, ports, project/branch groups, VS Code and MCP integration |
| 3 | [PortKit](https://github.com/chushijack/portkit) | Tauri desktop port manager with process-tree and controller-aware lifecycle logic |
| 4 | [Portiye](https://github.com/mustafasavul/portiye) | Cross-platform menu-bar port manager, history, process families, developer runtimes and devices |
| 5 | [PortKiller](https://github.com/productdevbook/port-killer) | Port scanning, favorites, watched ports, tray, tunnels and Kubernetes workflows |
| 6 | [PortWarden](https://github.com/coycs/portwarden) | Windows port/process inspector, service heuristics, bind exposure and command-line redaction |
| 7 | [Portview](https://github.com/Mapika/portview) | Rust TUI, Docker/SSH visibility and diagnostics |
| 8 | [PortForge](https://github.com/kabudu/portforge) | Rust TUI/CLI, project detection, Git, Docker/Podman, Kubernetes and health probes |
| 9 | [Portarium](https://github.com/y-tretyakov/portarium) | Tauri + CLI + TUI, project/service grouping and network topology |
| 10 | [Porter](https://github.com/t21dev/porter-app) | Tauri + Rust desktop/CLI/TUI, customizable port inventory and platform adapters |
| 11 | [OpenPorts](https://github.com/yashmahamulkar/openports) | Lightweight Python CLI/TUI port scanner with JSON/CSV and process control |
| 12 | [Port Radar](https://github.com/juansebsol/port-radar-mac) | Native macOS menu-bar app, project grouping, on-device explanations and tunnels |
| 13 | [PortWatch](https://github.com/dedsecrattle/PortWatch) | Rust TUI with TCP/UDP connections, process details and alert rules |
| 14 | [Port Butler](https://github.com/HDONG-X/PortButler) | CLI/TUI with explain-why commands, protected ports, kill plans and dry-run |
| 15 | [Kaval](https://github.com/AppachiTech/kaval) | Rust TUI/CLI with 140+ service labels, exposure hints and container-aware stops |
| 16 | [portctl](https://github.com/Cyberwex/portctl) | Go CLI/TUI, guard daemon, watcher and Docker support |
| 17 | [devports](https://github.com/selomrani/devports) | Cross-platform Go TUI for TCP listening ports and process control |
| 18 | [RunCove](https://github.com/AbyssWhalen/RunCove) | Windows-first service registry, launch groups, process trees, logs and restore |
| 19 | [RunHQ](https://github.com/erdembas/runhq) | Tauri/Rust local development cockpit for projects, services, ports, logs and workspace health |
| 20 | [WhoUseMyPort](https://whousemyport.com/) | GUI port inspector with protocol/state filters and process/PID search |
| 21 | [PortTraceX](https://porttracex.com/) | Local/remote/forwarded port diagnostics with process and framework labels |
| 22 | [Porthole](https://www.blake.ist/tools/porthole/) | Minimal macOS menu-bar port viewer grouped by local app |
| 23 | [Port Menu](https://macmenubar.app/app/port-menu) | macOS menu-bar view of local dev servers, branches and ports |
| 24 | [Port Monitor (Qt)](https://github.com/kadirmertabatay/port-monitor) | Desktop port monitor with pinning, sorting, filters, tray and notifications |
| 25 | [PortManager (Windows)](https://github.com/hayohio-bit/PortManager) | Windows desktop process/port utility |
| 26 | [PortMonitor (macOS)](https://github.com/hyattmatthew/PortMonitor) | macOS menu-bar monitor with per-port traffic and process termination |
| 27 | [Port Manager (Tauri)](https://github.com/clemane/port-manager) | Local ports plus Kubernetes forwards and tunnels |
| 28 | [NetGuard](https://github.com/DarshanSuresh/Net-Guard) | Flutter desktop TCP/UDP connection monitor and process control |
| 29 | [PortReaper](https://github.com/GateShears93/portreaper-port-process-manager) | Portable Windows port manager with process-tree stop and protected processes |
| 30 | [Portman](https://github.com/Ritiksuman07/Portman) | Go TUI for ports/processes plus saved launch profiles |
| 31 | [dkgl Port Manager](https://ruiqin.dev/en/projects/dkgl/) | Tauri port-management UI and release workflow example |
| 32 | [Portmon for JetBrains](https://plugins.jetbrains.com/plugin/25543-portmon) | IDE-embedded local port/process inspection |
| 33 | [Localhost Manager](https://github.com/GDP07/localhost-manager) | Localhost project and port workflow |
| 34 | [localhost-dashboard](https://github.com/sockulags/localhost-dashboard) | Localhost service dashboard |
| 35 | [PortDock](https://github.com/nguyenvietnhan/portdock) | Local port and process utility |
| 36 | [Process & Port Analyzer](https://www.backendside.com/processandportanalyzer.php) | Windows process, network and endpoint diagnostics |
| 37 | [Advanced PortChecker](https://codedead.com/software/advanced-portchecker/) | Port scanning and connection checks |
| 38 | [TCPView](https://learn.microsoft.com/sysinternals/downloads/tcpview) | Microsoft Sysinternals live TCP/UDP endpoint-to-process view |
| 39 | [CurrPorts](https://www.nirsoft.net/utils/cports.html) | NirSoft TCP/UDP connection viewer with process/user/path metadata and actions |

### B. Process explorers and system monitors (29)

These tools are not all local-development managers. They set the bar for process detail, system telemetry, navigation, sorting, tree inspection and reliability.

| # | Product | Comparison value |
|---:|---|---|
| 40 | [Windows Task Manager](https://support.microsoft.com/windows) | Baseline Windows process/resource UX |
| 41 | [Windows Resource Monitor](https://learn.microsoft.com/windows-server/administration/windows-commands/resmon) | Network listeners, connections and resource drill-down |
| 42 | [Process Explorer](https://learn.microsoft.com/sysinternals/downloads/process-explorer) | Deep process tree, handles, loaded modules and ownership |
| 43 | [System Informer](https://systeminformer.com/) | Advanced process tree, services, handles, connections and power-user actions |
| 44 | [Process Monitor](https://learn.microsoft.com/sysinternals/downloads/procmon) | File, registry, process and network event diagnostics |
| 45 | [Process Lasso](https://bitsum.com/) | Process automation, priorities and CPU affinity |
| 46 | [TMOP](https://github.com/tekikaito/tmop) | Rust desktop task manager with resource/per-process views |
| 47 | [Ferrotop](https://github.com/Freeflite/Ferrotop) | Rust Windows process explorer with tree/details/services/network views |
| 48 | [Open Task Manager](https://github.com/sabaoongfx/Open-Task-Manager) | Cross-platform task-manager-style desktop and terminal UI |
| 49 | [Mission Center](https://missioncenter.io/) | Rust/GTK monitor for CPU, RAM, disk, network, GPU, apps and services |
| 50 | [GNOME System Monitor](https://apps.gnome.org/) | Linux process/resource monitor |
| 51 | [KDE Plasma System Monitor](https://apps.kde.org/plasma-systemmonitor/) | Linux system monitor with flexible pages and sensors |
| 52 | [MATE System Monitor](https://mate-desktop.org/) | Linux process and resource monitor |
| 53 | [Xfce Task Manager](https://docs.xfce.org/apps/xfce4-taskmanager/start) | Lightweight Linux process manager |
| 54 | [Activity Monitor](https://support.apple.com/guide/activity-monitor/welcome/mac) | macOS process, energy, memory and network baseline |
| 55 | [htop](https://htop.dev/) | Interactive process tree, filtering, sorting and signals |
| 56 | [btop](https://github.com/aristocratos/btop) | System telemetry and process dashboard |
| 57 | [bottom](https://github.com/ClementTsang/bottom) | Rust TUI for CPU, memory, network, disks and processes |
| 58 | [procs](https://github.com/dalance/procs) | Rust process viewer with richer columns and filters |
| 59 | [Glances](https://github.com/nicolargo/glances) | Broad system monitoring with export/API options |
| 60 | [zenith](https://github.com/bvaisvil/zenith) | Terminal system resource monitor |
| 61 | [gotop](https://github.com/xxxserxxx/gotop) | Go terminal system monitor |
| 62 | [atop](https://www.atoptool.nl/) | Historical and live system/process accounting |
| 63 | [nmon](https://nmon.sourceforge.io/) | System performance monitor |
| 64 | [Stacer](https://github.com/oguzhaninan/Stacer) | Linux system dashboard and maintenance UI |
| 65 | [SysMonTask](https://github.com/KrispyCamel4u/SysMonTask) | Linux task-manager-like system monitor |
| 66 | [Resources](https://flathub.org/apps/net.nokyan.Resources) | GNOME process/resource monitor |
| 67 | [Netdata](https://www.netdata.cloud/) | High-resolution system/service telemetry and dashboards |
| 68 | [Portmaster](https://safing.io/) | Per-app network visibility and network-control UX |

### C. Local development, service and container managers (32)

These products solve adjacent parts of the same workflow: discovering projects, starting/stopping stacks, grouping services, viewing logs, inspecting containers or supervising child processes.

| # | Product | Comparison value |
|---:|---|---|
| 69 | [Envora](https://github.com/Simoon-F/envora) | Tauri runtime, local services and configuration manager |
| 70 | [DevDock](https://github.com/iamtashanto/DevDock) | Electron all-in-one developer desktop: processes, ports, projects, databases, Docker, Git and terminal |
| 71 | [Canopy](https://canopydev.app/) | Native macOS Docker development environment onboarding and service dashboard |
| 72 | [DevRig](https://github.com/steveyackey/devrig) | Local dev orchestrator with dependency order and OpenTelemetry dashboard |
| 73 | [Dev Cockpit](https://devcockpit.app/) | CLI system cockpit for processes, services, Docker, network and health |
| 74 | [Hakko](https://www.runhakko.app/) | Local project-stack launcher with service cards and logs |
| 75 | [Docker Desktop](https://www.docker.com/products/docker-desktop/) | Container/process/port visibility and lifecycle |
| 76 | [Podman Desktop](https://podman-desktop.io/) | Container and Kubernetes desktop management |
| 77 | [Rancher Desktop](https://rancherdesktop.io/) | Local Kubernetes and container runtime management |
| 78 | [OrbStack](https://orbstack.dev/) | macOS Docker/Linux environment and service tooling |
| 79 | [Portainer](https://www.portainer.io/) | Container, stack, volume and network management |
| 80 | [LazyDocker](https://github.com/jesseduffield/lazydocker) | TUI for Docker containers, logs and lifecycle |
| 81 | [Dockge](https://github.com/louislam/dockge) | Docker Compose stack manager |
| 82 | [Komodo](https://komo.do/) | Infrastructure, deployment and Docker Compose management |
| 83 | [Yacht](https://github.com/SelfhostedPro/Yacht) | Docker web management |
| 84 | [Dockhand](https://github.com/Finsys/dockhand) | Docker management UI |
| 85 | [Arcane](https://github.com/getarcaneapp/arcane) | Docker management UI |
| 86 | [K9s](https://github.com/derailed/k9s) | Kubernetes terminal operations and resource/log inspection |
| 87 | [Lens](https://k8slens.dev/) | Kubernetes desktop IDE |
| 88 | [Headlamp](https://headlamp.dev/) | Kubernetes dashboard and extensible UI |
| 89 | [Foreman](https://github.com/ddollar/foreman) | Procfile-based process orchestration |
| 90 | [Overmind](https://github.com/DarthSim/overmind) | Procfile process manager with tmux-backed interaction |
| 91 | [mprocs](https://github.com/pvolok/mprocs) | TUI for running multiple commands and viewing separate logs |
| 92 | [Hivemind](https://github.com/DarthSim/hivemind) | Lightweight Procfile process runner |
| 93 | [PM2](https://pm2.keymetrics.io/) | Process manager and monitor for Node workloads |
| 94 | [Supervisor](http://supervisord.org/) | Unix process supervision and restart control |
| 95 | [NSSM](https://nssm.cc/) | Windows service wrapper for ordinary executables |
| 96 | [WinSW](https://github.com/winsw/winsw) | Windows Service Wrapper |
| 97 | [systemd](https://systemd.io/) | Linux service/process lifecycle manager |
| 98 | [Docker Compose](https://docs.docker.com/compose/) | Declarative multi-service local stacks |
| 99 | [Concurrently](https://github.com/open-cli-tools/concurrently) | Run multiple development commands with separate output |
| 100 | [Turbo](https://turbo.build/) | Monorepo task orchestration and caching |

## 2. Closest competitors: what the code and UI actually teach us

### OpenEnd — strongest Windows dashboard reference

OpenEnd is a Windows-only Wails/Go + React desktop app. Its visible product surface is already much broader than ProcNest: Dashboard, Processes, Ports, Network, Cleanup, Logs and Settings. It shows resource data and network traffic, provides project grouping and supports configurable protection rules.

Source-level observations:
- Windows port scanning enumerates both TCP and UDP connection tables, indexes distinct PIDs, and enriches them with process creation time, executable path, name and protection status.
- Project grouping supports persisted user rules mapping a directory (and descendants) to a project, including explicit exclusions.
- UI grouping distinguishes project, application and unknown ownership. It deduplicates processes by PID + creation time before aggregating memory, avoiding double counting when one process owns multiple ports.
- Tests exist for scanners, CPU sampling, project rules, protection, cleanup, network monitoring and UI behavior.

**Lesson:** group data by project while keeping application/unknown ownership visible. Use process creation time in joins. A dashboard should offer meaningful views and operational history, not just four summary cards.

### RunHQ — strongest overall “local dev cockpit” reference

RunHQ is Tauri + Rust + React. Its site explicitly presents the actual React surface and a multi-project workspace rather than a static concept mock-up. The repo has distinct Rust modules for scanning, ports, services, process supervision, logs, resources and Tauri IPC.

Source-level observations:
- Project discovery is provider-based. It walks a selected root to a bounded depth, ignores dependency/build/cache directories, and produces command suggestions from manifests. Suggestions are presented for user confirmation, not auto-run decisions.
- The Node provider reads package.json, recognizes npm/pnpm/yarn/bun lockfiles, and suggests scripts such as dev, start, serve and watch.
- Docker provider recognizes Compose files and Dockerfiles and suggests common commands.
- Services have structured working directories, named commands, tags, configured ports and lifecycle settings.
- Process supervision supports multiple commands per service, PTY output, per-service log buffers and graceful shutdown with a grace period before force termination.
- A shared resource sampler updates service CPU/memory about every two seconds.
- Ports are currently intentionally focused on TCP listeners, and ancestor PID chains let the UI connect worker processes to a supervised service.

**Lesson:** project discovery, service registry, logs, service control and port ownership should share one data model. Do not bolt these together as unrelated pages.

### RunCove — strongest Windows-first lifecycle reference

RunCove is extremely close to the problem space: Windows-first Tauri desktop app, project discovery, registered launch configurations, named start groups, process-tree control, logs and restore.

Strong patterns from its design:
- program, args[] and cwd are stored separately instead of building arbitrary shell strings.
- Discovered projects are suggestions; the user confirms what becomes registered.
- A clear trust order distinguishes RunCove-managed processes, explicitly confirmed associations and inferred matches.
- Managed child processes are grouped with Windows Job Objects.
- Process state includes Idle, Starting, Running, Conflict, Exited and Unknown.
- Log capture is bounded; file archiving is opt-in and documents the possibility of secrets in child output.
- An elevated read-only mode expands visibility without silently enabling destructive actions.
- Before stopping an external process tree, the app revalidates PID, start time, executable path and association.

**Lesson:** a user-visible Running badge must be based on observed state, not a stale record. Ownership must be explicit, and destructive actions must revalidate the exact process instance.

### PortPilot — strongest app registry and workflow UX reference

PortPilot has two complementary surfaces: an Active Ports inventory and a My Apps registry. The app registry stores command, working directory, preferred port/fallback range, project grouping and launch behavior. Screenshots show a dense but practical table, a project list with Start/Stop controls, and an Add App form with Browse/Auto-detect.

Its current public feature set also describes:
- Port reservation, health checks and conflict resolution.
- Framework-based port suggestions.
- Group stack presets, crash notifications and QR/LAN URL sharing.
- VS Code extension and MCP tools.

Public issues exposed real edge cases:
- Externally started apps could be visible as listening but not be treated as managed apps.
- Stale runtime entries could remain labeled crashed after the real process was gone.
- History could record a preferred port instead of the actual port selected by a fallback.
- A parser bug affected non-English Windows process scanning and was fixed.

**Lesson:** keep discovered OS state separate from configured/managed apps; store actual bound port; test Windows localization and stale-state reconciliation.

### PortKit — strongest controller-aware process-tree reference

PortKit uses Tauri 2 + Vue 3. Its Windows implementation walks an ancestor chain with a bounded depth and loop detection, then tries to identify the process controller. Detection checks Docker, Windows services and supervisors before treating a process as a plain application. The service detector combines executable name, command line and port heuristics.

**Lesson:** stopping a listener is often not the same as stopping the thing that owns its lifecycle. The correct action may be to stop a supervisor, Windows service or container instead.

### Portiye — useful examples of tray, history and specialized runtimes

Portiye demonstrates a compact menu-bar-first UI with a process detail panel, history, logs, runtime/device panels and explicit risk handling. Its public feature set covers emulators, simulators, containers and local AI runtimes.

**Lesson:** system-tray visibility and persistent history are valuable everyday workflows, but heuristic classifications must show their evidence and confidence. Runtime-specific integrations should not be mistaken for universal process ownership.

### PortWarden — useful exposure and privacy details

PortWarden makes local bind address and wildcard-bind exposure visible, recognizes common development services, and masks secret-looking command-line values before displaying them. It scans TCP listeners only and relies on PowerShell 7 on Windows.

**Lesson:** bind address matters. A service bound to localhost is different from one reachable on all interfaces. Command-line values can contain tokens and should not be shown or stored carelessly.

### Kaval and PortButler — safety-first CLI/TUI patterns

Kaval combines service detection, bind exposure, project/container attribution and supervisor-aware stop behavior. PortButler uses an explicit kill plan, protected ports, dry-run cleanup and a why explanation.

**Lesson:** do not make a destructive action the default response to a scan. Explain the target, risk and likely effect before offering an action.

### Porter and OpenPorts — discoverability and focused product lessons

Porter provides desktop, CLI and TUI surfaces with platform-specific backends; it also supports optional outgoing-connection visibility. OpenPorts demonstrates how far a small, installable CLI can go with filtering, JSON/CSV output and an instantly understandable use case.

**Lesson:** cross-platform design benefits from explicit platform adapters. A tiny CLI that solves one job well can earn more adoption than a desktop app with a polished dashboard but no compelling workflow.

## 3. What ProcNest does worse today

This comparison is against the current main prototype, not the long-term roadmap.

| Area | ProcNest today | Market baseline | Gap |
|---|---|---|---|
| Process inventory | PID, name, executable path, parent PID, start time, memory, CPU | Often adds owner/user, command line, CWD, uptime, icon, service type, threads, handles, permissions | **Large** |
| Socket inventory | TCP listeners and bound UDP endpoints | Many tools include TCP states, established connections, outgoing endpoints, bind exposure and per-app traffic | **Large** |
| Attribution | PID-based socket join; no project ownership | Project/application/unknown groups, worktrees, parent/supervisor matching, user rules | **Critical** |
| Process relationships | Parent PID field only | Expandable process tree, supervisor/controller detection, service/Job Object groups | **Critical** |
| Project discovery | None | Manifest-aware discovery for Node, Rust, Python, Go, .NET, Java, Docker Compose, etc. | **Critical** |
| Managed services | No start/stop/restore | Registered commands, stacks, logs, crash status, session restore, health checks | **Large** |
| Lifecycle safety | Read-only, no ownership receipts or stop plans yet | Process identity validation, protected rules, dry-run/confirm, controller-aware stops | **Critical before actions** |
| History | None | Scan history, port open/close events, operation logs, sessions and crash history | **Large** |
| Integrations | None | Docker/Podman, WSL, Kubernetes, IDEs, CLI/TUI, MCP | **Large** |
| System telemetry | Per-process CPU/RAM only | Per-core CPU, GPU/VRAM, disk, network throughput, fans and service metrics | **Medium** |
| Usability | Overview, processes, ports, search, protocol filter, inspector | Sorting, saved filters, favorites, custom labels, keyboard navigation, tray, notifications, themes, localization | **Medium/Large** |
| Packaging | Debug executable tested; release installer not yet proven | Portable ZIP/installers, checksums, CI, upgrade path, release verification | **Critical for public launch** |
| Quality evidence | Three Rust scanner tests, frontend build | Broader scanner, race, stale-state, permissions, soak, UI and end-to-end suites | **Critical** |

### The blunt assessment

Today ProcNest is a clean-looking prototype of a process/port viewer. It is not yet a developer environment manager. Several competitors already have the features that our README says we eventually want.

Tauri + React + Rust is not a differentiator: PortKit, Porter, Portarium and RunHQ already use similar foundations. A dark UI, four statistic cards, an auto-refresh timer and a process table are table stakes, not a product moat.

## 4. Where ProcNest should differentiate

Do not try to out-feature every project in the list. That would turn a small open-source tool into an unfinishable clone of Task Manager + Docker Desktop + RunHQ.

The most coherent direction is:

> **ProcNest is an explainable local process-ownership explorer for developers.**
>
> It answers: what is running, which project or supervisor owns it, why ProcNest believes that, what will be affected by stopping it, and which safe controller should receive the action.

The core data model should be an ownership graph:

**Project → service/stack → controller (IDE, terminal, service manager, container) → process tree → sockets**

Every edge should carry evidence:
- observed directly from the OS;
- inferred from working directory / manifest / command;
- inherited from a parent/controller;
- explicitly confirmed by the user;
- unknown or inaccessible.

Show confidence and the evidence behind every inferred association. A project guess must never silently become a destructive permission.

## 5. Recommended roadmap changes

### P0 — Make inventory trustworthy before adding actions

1. Replace raw PID-only joins with a process identity tuple: PID + creation/start time + executable identity.
2. Add explicit record states: observed, external, managed, inaccessible, exited, stale, unknown.
3. Extend the socket model to include TCP state, local/remote endpoints where available, and bind exposure (loopback vs wildcard).
4. Add process user/owner, command line with secret redaction, working directory and parent chain where permissions allow.
5. Keep scanner results as immutable snapshots and diff them; expose partial failures rather than returning an apparently empty inventory.
6. Add tests for temporary TCP/UDP listeners, established connections, PID reuse, process exit during scan, access-denied cases, IPv4/IPv6, localized Windows output and long-running refresh stability.

**Exit gate:** a port row is never incorrectly attributed to a different process instance, and missing OS information is never presented as certainty.

### P1 — Project discovery and ownership graph

1. Scan user-selected development roots only; never crawl every drive by default.
2. Add manifest providers for package.json, Cargo.toml, pyproject.toml, go.mod, .sln/.csproj, Maven/Gradle and Compose.
3. Ignore build/dependency/cache directories and cap scan depth.
4. Suggest commands and project candidates but require user confirmation before registering or launching them.
5. Resolve project ownership from working directory, manifest root, parent chain and explicit user rules.
6. Display project groups with processes, sockets, resource totals and an expandable controller/process tree.
7. Mark every relationship with evidence and confidence. Preserve unknown/unassigned processes.

**Exit gate:** the user can answer “which project owns this process?” and see why ProcNest believes the answer.

### P1 — Explainable diagnosis and safe control

1. Add “Why is this port occupied?” and “Why is this process still running?” explanations.
2. Identify supervisors and controllers: Windows services, Job Objects, Docker/Compose, WSL, shell/IDE parent processes where possible.
3. Build a preview/kill plan before any destructive operation.
4. Revalidate PID + creation time + executable immediately before acting.
5. Prefer controller-aware graceful stop; separate force stop; show the child-process impact.
6. Protect critical/system processes with default and user-configurable rules.
7. Log the action and final outcome.

**Exit gate:** the app refuses to stop a target whose identity or ownership is uncertain.

### P2 — Daily-workflow quality

1. Port favorites, watched ports, custom aliases, labels and ignore rules.
2. Scan/open/refresh shortcuts, keyboard navigation, sorting and saved filters.
3. Tray mode and notifications for watched-port transitions, crashes and conflicts.
4. Health checks for HTTP/TCP endpoints, with transparent timeouts and status.
5. Bounded history for port/process events and explicit retention controls.
6. Portable Windows build, installer, checksums, update verification, clean-machine install/uninstall tests.

### P3 — Integrations, only after the core is reliable

- Docker/Podman and Compose container ownership.
- WSL visibility with clear host/guest boundaries.
- Optional CLI and JSON output for scripts.
- Optional IDE/MCP integration with read-only-by-default tools.
- Additional platform scanners for Linux and macOS.

## 6. UI lessons

The strongest interfaces solve one workflow at a glance:
- **PortPilot:** separate app registry and live port inventory; fast project registration form.
- **OpenEnd:** navigation by operational concern (dashboard, processes, ports, network, cleanup, logs).
- **Porthole / Port Menu:** very compact glanceable list for users who want a menu-bar/quick-access view.
- **RunHQ / Canopy:** project-first service groups with commands, health and logs; the app is not just a list of PIDs.
- **Mission Center / System Informer:** strong process detail and resource history, plus dense but useful navigation.

ProcNest's current interface should not grow more statistic cards yet. The next visual work should be the ownership graph and project/service detail, not decoration.

## 7. Issues and community feedback

Public reports point to recurring problems:
- PortPilot issues described external listeners misclassified as managed apps, stale runtime records, and the preferred-port vs actual-bound-port mismatch. Those issues were closed with fixes, so they are lessons rather than claims of current defects.
- PortKiller issue history included broad cleanup affecting unrelated tunnels and long-session memory growth; later fixes moved cleanup toward PID/start-time tracking and addressed retained state.
- Reddit discussions around Procfile/process runners mention merged logs and difficulty interacting with individual process output; Overmind users value opening a process's own log/terminal. This supports keeping logs per process/service rather than flattening every output stream.
- System Informer is repeatedly recommended as a power-user process tool; its users value process-tree operations, detailed inspection and multi-select actions.

The recurring product lesson is not “add more buttons.” It is: correct attribution, clear lifecycle state, process-specific context, safe actions and durable operation history.

## 8. Source references

Core projects reviewed:
- https://github.com/SymphonyW/OpenEnd
- https://github.com/erdembas/runhq
- https://github.com/AbyssWhalen/RunCove
- https://github.com/m4cd4r4/PortPilot
- https://github.com/chushijack/portkit
- https://github.com/mustafasavul/portiye
- https://github.com/coycs/portwarden
- https://github.com/y-tretyakov/portarium
- https://github.com/kabudu/portforge
- https://github.com/t21dev/porter-app
- https://github.com/yashmahamulkar/openports
- https://github.com/AppachiTech/kaval
- https://github.com/HDONG-X/PortButler
- https://github.com/ClementTsang/bottom
- https://github.com/Freeflite/Ferrotop

Other product and UI references are linked in the 100-product catalogue above.
