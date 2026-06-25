# Security Policy

## Reporting a Vulnerability

Onefend is a security tool, and we take vulnerabilities in our own code seriously.

If you discover a security vulnerability, please report it responsibly:

1. **Do NOT open a public issue**
2. Email **emirataide38@gmail.com** with:
   - A description of the vulnerability
   - Steps to reproduce
   - Potential impact
   - Suggested fix (if any)

We will acknowledge receipt within 48 hours and aim to provide a fix or mitigation plan within 7 days.

## Scope

The following are in scope for security reports:

- **eBPF probe bypasses**: Ways an agent could evade Sentry interception
- **Privilege escalation**: Exploiting Onefend components to gain unauthorized access
- **Notary manipulation**: Tricking the AI analysis engine into allowing dangerous commands
- **IPC vulnerabilities**: Exploiting communication between Sentry, Notary, and Gateway
- **Policy bypasses**: Circumventing per-agent policy restrictions

## Out of Scope

- Vulnerabilities in third-party dependencies (report upstream)
- Issues requiring physical access to the machine
- Social engineering attacks
- Denial of service against the Notary API (rate limiting is planned)

## Supported Versions

| Version | Supported |
|---------|-----------|
| main branch | Yes |
| Older releases | Best effort |

## Security Design Principles

Onefend follows these security principles:

- **Defense in depth**: eBPF tracepoints + LSM hooks + AI analysis
- **Fail-open default**: If analysis fails, allow execution (configurable to fail-close)
- **Least privilege**: eBPF probe requires root; user-space components do not
- **No external telemetry**: All analysis runs locally
