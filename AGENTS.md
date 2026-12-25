# Merka.cloud platform

## Overview

Merka.cloud is a local-first multi-device Agent solution for managing personal and family devices. It is designed to simplify access to personal information and files no matter what device they are on, while also allowing interoperability with other merka clouds if approved.

## Technical Architecture

The core platform combines Tailnet and Bun, and supports extensions.

Use Bun for dependency management and workspace commands across the monorepo.
Keep the root `bun.lock` in sync with dependency changes. The Tauri desktop UI
is also part of the Bun workspace; Bun remains the runtime for local services
and the existing test suite.


A **Multi-Process Architecture** (1 Main Agent Daemon + 2 Managed Sub-Processes = 3 total Bun instances on every node) to provide balance of safety and performance.

### Desktop Configurator & Orchestrator (`apps/desktop`)

The Tauri 2 desktop app is the local configurator and lifecycle manager for Merka's Bun services. Use these names for its two modes:

- **Bootstrap mode:** The bundled setup and recovery UI detects the active OS user's local installation, prompts before installation or repair, and downloads and verifies Merka services and dependencies from the Internet. It remains available when the services are missing, unavailable, or incompatible.
- **Workspace mode:** The app displays UI flows served by `agent-core` and calls Merka services for cloud operations. The shell may bundle or cache resources, but the service delivers the evolving workspace. Credentials are kept by the Merka service, not the UI.

Transitions and recovery must be explicit: validate the active user's local files and service state, prompt for changes, and handle both a service that needs upgrading and a service that requires a newer desktop app. Do not equate an unreachable service with a missing installation. By default, Desktop owns the per-user agent lifetime: hiding the window keeps the tray/menu-bar app and services running, while explicit Quit or user logoff stops them. Machine-wide system-service elevation is scheduled post-MVP, not part of MVP setup. Extension management is a future capability.

The desktop app is a control plane, not a replacement for `agent-core`, `inference-service`, or `memory-service`. Keep service work in those processes and use a narrow, authenticated local IPC contract for lifecycle operations. Do not grant the UI general shell, filesystem, or machine-administrator access; run services with least privilege in the OS profile whose access they represent. An enrolled node or Tailnet identity does not grant a local profile access to another profile's credentials or data.

The initial app is scaffolding with a minimal Tauri first-start gate that can prompt for, download, verify against GitHub's published SHA-256 asset digest, and place `agent-core` in the active user's fixed Merka service home. It does not launch or supervise the agent. Profile mapping, service lifecycle management, signed update metadata and background updates, service-delivered UI, and extension management are not implemented. Design those operations with explicit authorization, integrity verification, clear per-profile scope, and recoverable updates before enabling them.

### Local Process Breakdown

1. **Main Agent & Network Daemon (`agent-core`)**
* **Role:** Orchestrates cluster state, tool execution, networking, and UI.
* **Executes:**
* SvelteKit C2 Dashboard served via `Bun.serve()`.
* Peer-to-Peer Yjs CRDT Sync engine over Tailscale WebSockets.
* Network identity and reachability (`tailscale whois`); cloud-local member and data authorization is enforced separately by Merka policy.
* Tool dispatcher & Scatter-Gather search aggregator.
* **Lifecycle:** MVP uses an app-managed per-user process; it runs while Merka Desktop remains active in the tray/menu bar and stops on explicit app quit or OS-user logoff. Machine-wide system-service elevation is post-MVP.

2. **Inference Engine Sub-Process (`inference-service`)**
* **Role:** Dedicated local LLM execution.
* **Executes:** `node-llama-cpp` wrapper listening on local port `13339` or a future OS IPC endpoint using an OpenAI-compatible endpoint.
* **Why Separate?** Isolates native C++ memory allocation and GPU/CPU thread pools from the main JS event loop. If inference crashes or OOMs, `agent-core` detects the process exit and may restart it. External inference is disabled by default (monthly cap $0); it requires Desktop Settings configuration, an API key, explicit automatic-fallback opt-in, and request and monthly usage limits. Only confirmed local unavailability before any response is emitted may trigger one fallback; interrupted or partially streamed requests are never silently replayed externally.

3. **Background Indexer & Memory Process (`memory-service`)**
* **Role:** Cross-platform file indexing with detailed content extraction, LLM-driven text and image analysis, video frame analysis sampled every 10 seconds, and vector indexing.
* **Executes:** Disk walking, text chunking, and derived index data written to local `bun:sqlite` using `sqlite-vec`.
* **Why Separate?** Prevents heavy disk I/O and vector calculations from causing micro-stutters in the SvelteKit dashboard or delaying network packet processing in `agent-core`.

### Architectural Layers Summary

| Layer | Tech Stack | Execution Model (Local Node) | Mesh Scope (Tailscale) |
| --- | --- | --- | --- |
| **Networking & Identity** | Tailscale + Native Bun WS | Embedded in `agent-core` | Direct P2P encrypted mesh between all nodes; zero-trust identity via `tailscale whois`. |
| **State Synchronization** | Yjs CRDT over Bun WebSockets | Embedded in `agent-core` | Masterless distributed state map; mathematically merges config, active tasks, and event logs across all nodes. |
| **User Interface (C2)** | SvelteKit (Svelte 5) | Embedded in `agent-core` (`Bun.serve()`) | Fixed node port `13338`; access only through the configured, authorized local or Merka cloud interface. |
| **Local Inference** | `node-llama-cpp` (CUDA / Metal) | **Isolated Bun process** (`localhost` IPC) | Hardware-accelerated local LLM inference; explicitly configured external fallback is managed and limited by `agent-core`. |
| **Short-Term Memory** | Yjs CRDT Scratchpad | In-memory within `agent-core` | Replicated across all mesh nodes in real time. |
| **Long-Term Vector Memory** | `bun:sqlite` + `sqlite-vec` | Shared between `agent-core` & `memory-service` | **CQRS Pattern:** Events synced via CRDT; vectors materialized locally into SQLite. Queries use Scatter-Gather. |
| **Filesystem Indexing** | Local crawler + `sqlite-vec` | **`memory-service` child process, reached over per-user IPC** | Default indexing runs in the active user's context; cross-device search is executed via WebSocket Scatter-Gather RPC. |

### Process Topology

The MVP topology is Merka Desktop managing one per-user `agent-core`, which supervises the inference and memory subprocesses. The app stays alive in the tray/menu bar when its window is hidden; explicit Quit or user logoff stops this runtime. Machine-wide system-service elevation is scheduled post-MVP.

`agent-core` uses fixed node port `13338`, and `inference-service` uses fixed node port `13339`. `memory-service` is a child process communicating with `agent-core` over per-user IPC, not a fixed TCP port. Keep these ports stable for mesh discovery; when another OS-user session already owns the Merka port, Desktop warns and does not silently choose another port or start a competing agent. Dynamic per-user port discovery is deferred.

## Security Architecture
