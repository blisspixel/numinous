# Package platforms

Date: 2026-10-17. Status: accepted.

## Context

Published packages are built on GitHub-hosted runners. `ubuntu-22.04` is
deprecated and reaches full removal on 2027-04-17, with brownouts before
that. `ubuntu-latest` starts moving from 24.04 to 26.04 on 2026-10-19.
macOS 13 is outside Apple's security updates.

## Decision

Linux jobs name `ubuntu-24.04` instead of `ubuntu-latest`. Published Linux
packages therefore link glibc 2.39. CI also runs a locked workspace check on
`ubuntu-26.04`, so the next runner image is exercised before any later move.

Published macOS packages are Apple silicon only (`aarch64-apple-darwin`),
built and smoked on `macos-26`. `MACOSX_DEPLOYMENT_TARGET` is 15.0, which is
macOS 15 Sequoia: the oldest release Apple still updates that those runners
actually build. Intel macOS is not a published package. PLAY.md and VERIFY.md
state these floors.

## Consequences

A tag during the `ubuntu-latest` migration does not change the Linux package
floor by surprise. Players on macOS 14 and earlier, and on Intel Macs, are
outside the published packages. They can still build from source.

Amendment, 2026-12-07: release packaging moved to the current `macos-26` and
`macos-26-intel` hosted runners while keeping `MACOSX_DEPLOYMENT_TARGET` at
15.0 and Linux packaging on `ubuntu-24.04` (glibc 2.39). Raising the macOS or
glibc runtime floors remains a separate product decision.

Amendment, 2026-12-30: the Intel package returns to `macos-15-intel`. On
`macos-26-intel`, main CI cancelled `package x86_64-apple-darwin` after the
30 minute job timeout in 6 of 53 attempt-1 runs from 2026-12-15 through
2026-12-29. Surviving job metadata placed the stall in `Build release
binaries` or `actions/checkout`, not in the smoke steps; cancelled job logs
were missing (`BlobNotFound`), matching the hosted-runner report in
actions/runner-images#15582. Apple silicon `macos-26` had zero cancellations
in the same window, so it stays. `MACOSX_DEPLOYMENT_TARGET` remains 15.0.

Amendment, 2026-12-31: package runners stay on the newest GA OS images.
GitHub's hosted-runner reference lists Intel labels `macos-15-intel` and
`macos-26-intel`; the actions/runner-images Available Images table names
`macos-26-intel` for macOS 26 x64. The Intel package returns to
`macos-26-intel`. Apple silicon stays on `macos-26`. Runtime floor remains
`MACOSX_DEPLOYMENT_TARGET` 15.0.

Amendment, 2026-12-31: drop Intel macOS packaging. Remove
`x86_64-apple-darwin` from the release matrix, attestation subjects, SBOM
native inventory, installer target map, and clean-machine gate. Keep Apple
silicon on `macos-26` with `MACOSX_DEPLOYMENT_TARGET` 15.0. Linux stays on
`ubuntu-24.04` (glibc 2.39). Windows stays on `x86_64-pc-windows-msvc`.
