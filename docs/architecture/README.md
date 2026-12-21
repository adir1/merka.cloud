# Architecture

- [Platform overview](platform-overview.md) — preserved functional architecture.
- [Agent-core REST API design](agent-core-rest-api.md) — proposed service-owned HTTP contract, responsibilities, trust boundaries, and OpenAPI decisions.
- [Security architecture](security.md) — Tailnet-based identity, cloud boundaries, enrollment, and trust.
- [Device status tracking](device-status-tracking.md) — Yjs presence timestamps, mesh isolation, and service availability signals.
- [Desktop-first setup](desktop-first-setup.md) — proposed cross-platform desktop target and shared-computer identity model.
- [Mobile app design](mobile-app-design.md) — proposed mobile MVP, key journeys, and dependencies.
- [Local model management](local-model-management.md) — curated static catalog, hardware-aware selection, and offline model lifecycle.
- [Extensibility and services](extensibility.md) — proposed cloud-wide service registry, local extensions, marketplace boundary, and open design challenges.
- [File layout and installation](file-layout.md) — per-user Bun service home and its relationship to the separately installed desktop app.
- [Monorepo foundation](../decisions/0001-monorepo-foundation.md) — initial module boundaries and scaffold choices.
- [Desktop and service release artifacts](../decisions/0002-release-artifacts.md) — SemVer release train, first-install order, and initial Windows/macOS packages.

Treat the service contracts in `modules/core` as a starting point. Record transport, protocol compatibility (using unversioned API paths), lifecycle, persistence, and trust decisions here before expanding them.

## Release process

1. For a stable release, choose the next SemVer `X.Y.Z` and set it consistently in the desktop package, Tauri config, and all three service packages; keep the root `bun.lock` synchronized. A pull request to `main` runs verification and builds but does not publish a release.
2. Merging to `main` automatically builds the desktop and service artifacts and publishes a uniquely versioned prerelease (`vX.Y.Z-<run>.<attempt>`) with its manifest, checksums, and provenance attestation. Windows prereleases include the NSIS installer, not MSI.
3. To publish a stable release, push a matching `vX.Y.Z` tag to the versioned commit on `main`. CI validates the tag against the component versions, rebuilds the artifacts (including both Windows MSI and NSIS installers), and publishes the stable release. Releases are immutable; use a new version rather than replacing an existing tag.

## Acknowledgements

The workspace-file layout (SOUL.md, IDENTITY.md, USER.md, AGENTS.md, MEMORY.md, HEARTBEAT.md, BOOTSTRAP.md and daily memory/YYYY-MM-DD.md notes) follows OpenClaw (MIT).
