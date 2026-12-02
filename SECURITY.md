# Security Policy

## Supported Versions

| Version | Supported   |
| ------- | ----------- |
| 1.0.x   | Supported   |
| < 1.0   | Unsupported |

## Reporting a Vulnerability

We take the security of **Lingua** seriously. If you discover a security vulnerability, flaw, or arbitrary code execution risk, please **do not** open a public GitHub issue.

### How to Report

1. **Private Disclosure:** Report the issue privately using the repository's **Security** tab → **Advisories** → **Report a vulnerability**, or by contacting the maintainer directly.
2. **Information to Include:**
   - A detailed description of the vulnerability.
   - Steps or proof-of-concept (PoC) code to reproduce the issue safely.
   - Potential impact on users or host systems.

> [!CAUTION]
> Because the app sends the user's application programming interface keys to remote AI providers, renders model output, and loads a local settings file, issues involving key leakage in logs or error messages, unsafe handling of model output, path traversal in the settings file, or command/process boundary mistakes are especially relevant.

### Response Timeline

- **Acknowledgment:** (should be) Within 48 hours of receipt.
- **Status Update:** (should be) Within 7 days with a plan for remediation.
- **Fix & Public Disclosure:** A patch should be developed and released in the next patch version before public disclosure.
