# Merka Desktop

The Tauri 2 desktop configurator and orchestrator scaffold has two intended modes:

- **Bootstrap mode** uses bundled setup and recovery UI to check the active OS user's local files and services and, with the user's confirmation, download, install, repair, and update Merka services and dependencies from the Internet.
- **Workspace mode** displays the evolving UI served by `agent-core` and delegates cloud operations and credentials to Merka services. The shell may bundle or cache resources, but closing it must not stop the services or prevent access by authorized cloud devices.

Transitions and recovery are explicit, including a prompt to upgrade the desktop app when the service is too new. The first-start gate installs the initial `agent-core` binary, but profile mapping, service lifecycle management, updates, service-delivered UI, and extension management are not implemented. The shell does not replace `agent-core` or provide the UI with general shell or filesystem access. See the [desktop-first setup proposal](../../docs/architecture/desktop-first-setup.md) for the shared-computer security and onboarding model.

In the native Tauri app, `src/main.ts` first checks for
`%USERPROFILE%\merka\services\bin\agent-core.exe` on Windows or
`~/merka/services/bin/agent-core` on macOS. If it is absent, a startup gate
asks before downloading the latest matching GitHub Release asset into that
fixed location. Releases are discovered from the official
`worlddelights/merka.cloud` GitHub repository. The installer shows download
and install progress, checks GitHub's published SHA-256 digest, and records the
installed version under `services/installed.json`. Declining exits the app. If
the binary already exists, startup proceeds without checking for a newer
release. This flow does not yet launch or supervise `agent-core`.

The browser-based Bootstrap preview skips native installation detection and
starts directly at the Dashboard. Its Dashboard and Getting Started screens
remain previews; service status is unknown, and cloud creation and joining are
unavailable. Workspace mode is not a bundled dashboard or an unauthenticated
service URL: its future service-delivered UI requires verified local service
state, compatibility and an authorized session, with Bootstrap remaining
available for recovery.

For the approved cross-platform visual and accessibility direction, see the [style guide](../../docs/design/style-guide.md).
The [initial screens specification](../../docs/desktop/initial-screens.md) describes the MVP flow. Future model recommendations and local inference are service responsibilities, described in [local model management](../../docs/architecture/local-model-management.md); they are not implemented in the desktop preview.

## Development

From the repository root:

```sh
bun install
bun run dev:desktop
```

Building a native app bundle requires Bun, Rust, and the platform-specific prerequisites in the [Tauri guide](https://v2.tauri.app/start/prerequisites/):

```sh
bun run build:desktop
```

The desktop bundle icons are generated from `app-icon.svg` using
`bun run --filter @merka/desktop tauri icon app-icon.svg`.

## CI release packages

The [package and release workflow](../../.github/workflows/release.yml) builds
Windows x64/ARM64 and Apple Silicon macOS Tauri installers, plus standalone
`agent-core`, `inference-service`, and `memory-service` executables for Windows
x64/ARM64 and macOS ARM64. A push to `main` creates a SemVer prerelease; a
matching `vX.Y.Z` tag creates a stable release. Keep all four component
versions aligned as described in [ADR 0002](../../docs/decisions/0002-release-artifacts.md).

These are unsigned local-testing packages. The first-install gate is
interactive and checks the agent asset against GitHub's HTTPS release API
digest; this digest is not a publisher signature. Background updates and
unattended installation remain disabled until signed release metadata and a
verifier exist. `agent-core` does not yet supervise or update the other
services. Do not treat checksums or build attestations as authorization to
auto-update packages.

### Pending cross-platform validation

The Tauri CLI and esbuild have not yet been verified from a clean Bun install
on every supported desktop platform. Before treating desktop setup as
cross-platform validated, run these checks from a fresh checkout on macOS,
Windows, and Linux:

```sh
bun install --frozen-lockfile
bun run --filter @merka/desktop tauri --version
bun run --filter @merka/desktop build:ui
```

Confirm the Tauri CLI executable is available and the UI build completes,
including esbuild's transform step. If Bun blocks a required dependency
lifecycle script, trust only the specific dependency that requires it and
repeat the clean-install checks.
