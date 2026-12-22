# Security Policy

## Reporting a vulnerability

Please do not publish exploitable vulnerabilities in a public issue. Contact the repository owner privately through GitHub's security advisory feature.

Include the affected version or commit, impact, reproduction steps and any relevant logs with secrets removed.

## Security principles

- Core process and socket inventory runs locally.
- The prototype does not send process data to a remote service.
- The prototype does not read command-line arguments or environment-variable values.
- The prototype does not terminate or modify processes.
- Unknown ownership and permission failures must remain explicit.

Future features that start or stop processes require a documented threat model, identity revalidation and tests against unrelated-process termination.

