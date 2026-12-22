# ProcNest Safety Model

Process management is powerful, and a mistaken termination can destroy work or take down unrelated services. Safety is a product requirement, not a checkbox.

## 1. Discovery is not ownership

ProcNest must distinguish at least these states:

- **Managed:** ProcNest started the process and has a trustworthy record of its identity.
- **Discovered:** the process exists, but ProcNest did not start it.
- **Unknown:** available metadata is insufficient to make a reliable attribution.
- **Exited / stale:** a previously recorded process identity no longer exists.
- **Inaccessible:** Windows denied access to some or all process metadata.

A process using a familiar port or executable name is not thereby managed by ProcNest.

## 2. Stable process identity

A PID is reusable. Any persisted or delayed action must use a stronger identity, at minimum:

- PID;
- process creation/start timestamp;
- executable path or another available identity attribute when accessible.

Immediately before a destructive action, ProcNest must revalidate that the PID still refers to the same process identity. If it cannot, it must abort rather than risk acting on a different process.

## 3. Narrowly scoped actions

- Never use wildcard or broad name-based process termination.
- Never kill every process matching a port, executable name, or command-line substring.
- Never perform bulk cleanup of processes ProcNest did not start.
- Prefer graceful shutdown for managed processes.
- Make force-stop a separate, explicit action.
- Show the exact target and likely impact before termination.
- If a service manager, container runtime, or supervisor owns a workload, prefer asking that controller to stop it rather than killing an arbitrary child process.

## 4. Risk-aware UX

The interface should clearly warn about:

- system and security processes;
- Windows services;
- elevated processes;
- critical shells, desktop components, and development tools with unsaved work;
- process trees where stopping descendants may affect unrelated work.

Warnings must explain the reason. A generic scary dialog is not a substitute for accurate risk information.

## 5. Data minimization

- Keep process inspection local by default.
- Do not send process inventories or command lines to a server.
- Do not read environment variables by default; they frequently contain tokens and credentials.
- Treat command-line arguments as potentially sensitive. Redact likely secrets in UI and avoid persisting full command lines unless a future, explicit user-controlled setting is designed.
- Keep diagnostic history bounded and user-clearable.
- No mandatory telemetry or account.

## 6. Failure behavior

- Access denied must be a visible state, not an application crash.
- If a process exits between discovery and action, report that it already exited.
- If PID identity changed, abort.
- If only part of a process group stopped, report exactly what happened.
- When ownership or impact is uncertain, prefer read-only diagnostics.

## 7. Testing requirements

Destructive process-control features must not ship without tests for:

- PID reuse and stale records;
- process exit between selection and action;
- unrelated processes sharing a name;
- external processes using the same port as a managed process;
- parent/child trees with unrelated descendants;
- permission-denied and elevated-process cases;
- graceful-stop timeout and force-stop confirmation;
- repeated monitoring for memory and handle leaks.

## Safety invariant

**ProcNest must never claim ownership it cannot prove, and must never perform a destructive action when the target process identity is ambiguous.**
