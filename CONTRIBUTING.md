# Contributing to ProcNest

Thanks for taking an interest in ProcNest.

The project is currently in its specification and prototype-planning stage. The most useful contributions right now are careful bug reports from comparable tools, architecture discussions, small reproducible experiments, and feedback from real developer workflows.

## Before opening an issue

- Search existing issues to avoid duplicates.
- Include your operating system and relevant tool/runtime versions.
- For a bug report, include clear reproduction steps and expected vs. actual behavior.
- Do not include tokens, passwords, private command lines, or other secrets in logs.

## Safety-sensitive changes

Changes that inspect or terminate processes require extra care.

- Never introduce broad process-name or wildcard termination.
- Do not treat a port match as proof that ProcNest owns a process.
- Preserve the distinction between managed and externally discovered processes.
- Add tests for PID reuse, stale records, process-exit races, and permission failures.
- Explain uncertainty instead of silently guessing.

## Pull requests

For now, keep contributions small and focused. Describe the problem, the approach, the trade-offs, and how the change was tested. Large architectural changes should begin with an issue or design discussion.
