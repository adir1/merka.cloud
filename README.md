# Merka.cloud

Merka.cloud is a local-first, multi-device agent platform. The local services, shared protocol, portal, mobile app, and Tauri desktop app are managed in a Bun workspace.

## Workspace

| Path | Responsibility |
| --- | --- |
| `modules/agent-core` | Local orchestration, mesh state, tool dispatch, and dashboard |
| `modules/inference-service` | Isolated local model inference |
| `modules/memory-service` | Local indexing and long-term memory |
| `modules/core` | Shared, versioned protocol types |
| `apps/portal` | Cloudflare Workers portal scaffold; target is a public cryptographic discovery directory |
| `apps/mobile` | Expo development-build app with `llama.rn` |
| `apps/desktop` | Tauri 2 desktop configurator and orchestrator scaffold for local Bun services |
| `docs/` | Architecture, API/protocol references, and decision records |
| `infra/` | Existing deployment and infrastructure configuration |
| `tools/fabric` | Existing Fabric and transcript utilities |

The desktop app has two intended modes: **Bootstrap mode** guides Internet-based service installation and recovery, while **Workspace mode** displays UI flows delivered by the Merka service and delegates cloud operations to it. By default, Desktop starts `agent-core` in the active OS user's context and keeps it running while the app remains in the tray/menu bar; explicit Quit or user logoff stops it. Machine-wide system-service elevation is scheduled post-MVP and is not part of MVP setup. The current Tauri 2 scaffold implements neither mode's service integration, installation, profile mapping, updates, nor extension management; those operations require an explicit authorization and integrity model.

The [desktop-first setup proposal](docs/architecture/desktop-first-setup.md) records the initial per-user lifecycle and shared-computer boundaries; platform-specific service integration and onboarding flows remain under design. The desktop shell is a local control plane, not a replacement for the Bun services. It must not treat node or Tailnet membership as profile authorization or receive broad shell/filesystem privileges.

## Getting started

Install [Bun](https://bun.sh), then install the Bun workspace dependencies and run:

```sh
bun install
bun run dev:agent-core
```

The local services bind to loopback by default. `agent-core` uses port `13338` and `inference-service` uses `13339`; both expose a `/health` endpoint. `memory-service` currently uses port `3002` for a temporary health-only listener. Its intended communication with `agent-core` is per-user IPC, with the cross-platform transport still to be designed.

## Desktop app

The Tauri 2 desktop app is part of the Bun workspace and requires a Rust toolchain and the platform prerequisites listed in the [Tauri prerequisites guide](https://v2.tauri.app/start/prerequisites/). From the repository root, install dependencies and start it with:

```sh
bun install
bun run dev:desktop
```

Build a native app bundle with `bun run build:desktop`. This scaffolds the desktop shell and UI only; it does not yet install, configure, start, or update Bun services.

See each module's README for its current scope. The previous infrastructure guide is preserved at [`docs/archive/legacy-infrastructure.md`](docs/archive/legacy-infrastructure.md).
