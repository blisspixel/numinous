# Security Policy

Numinous is a local-first, offline-capable Rust application with no telemetry,
no phone-home analytics, and no required cloud backend.

## Supported Versions

Security fixes land on `main` and ship in the next tagged release. Because the
project is in active alpha development, only the latest tagged release and
`main` receive fixes.

| Release | Supported |
|---|---|
| Latest tagged release (`0.5.0-alpha.*`) | Yes |
| Older prereleases | No |

## Reporting a Vulnerability

Please report suspected security issues privately rather than opening a public
issue:

1. Use [GitHub Security Advisories](https://github.com/blisspixel/numinous/security/advisories/new)
   for this repository.
2. Include the affected component (core, App, CLI, MCP server, installer, or
   release packaging), reproduction steps, and the commit or release tag tested.

The maintainer will acknowledge reports, investigate, and coordinate disclosure
once a fix is verified.

## Release Provenance and Verification

Every tagged release archive and its SPDX SBOM carry keyless Sigstore build
attestations bound to the tagged commit and the release attestation workflow.
See [VERIFY.md](VERIFY.md) for verification commands with GitHub CLI and for
the download-first path when GitHub CLI is not installed.

## Security Boundaries

- **Core safety:** the workspace enforces `#![forbid(unsafe_code)]`, locked
  dependencies, `cargo audit`, `cargo deny`, and CodeQL scanning in CI.
- **No hidden network traffic:** play never phones home. Network access occurs
  only for explicit release checks/updates (`numinous update`), installer
  downloads, or opt-in AI soundtrack generation (`numinous tune2 --yes`,
  requiring `ELEVENLABS_API_KEY`). Local chiptune synthesis (`numinous tune`)
  stays offline.
- **Bounded inputs and files:** `.num` creations, `numinous://` links, Studio
  expressions, archive extraction, and local persistence paths enforce strict
  size, grammar, and path-containment caps. See [docs/EXTENSIBILITY.md](docs/EXTENSIBILITY.md).
