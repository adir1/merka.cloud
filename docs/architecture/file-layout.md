# Merka file layout and installation

- **Status:** Decided Nov 14, 2026 (Pure B — one visible Merka service folder under the user profile). The earlier OS-native app-data proposal for the Bun components is superseded. The Tauri first-start `agent-core` download is implemented; broader service lifecycle behavior remains to be implemented.
- **Scope:** The on-disk layout and lifecycle of a desktop node's Bun components, and their relationship to the separately installed Tauri app. Mobile storage is out of scope.

## 1. Decision

Desktop installation has two distinct components:

1. **Tauri desktop app:** Installed in the platform's normal application location according to its distribution channel and OS conventions, including app stores where supported. Its bundle is not installed inside the Merka service folder.
2. **Merka Bun components:** Installed and run for the active OS user from one visible folder under that user's profile, with the same inner structure on every OS:

- macOS: `~/merka/`
- Windows: `%USERPROFILE%\merka\`
- Linux: `~/merka/`

The app detects whether the Bun components are installed for the active OS user and guides their installation or configuration when needed. The Merka service home must not be offered at a shared or external path; the app must warn if the user moves it to one manually (see §3). OS-managed service registrations may reside outside this folder.

## 2. Layout

```
~/merka/
  clouds/<cloud-id>/    cloud.json  topology.json  node.key  node.lease  owner.key-ref
  profiles/<profile-id>/  memory.sqlite  chats/  index/      (sqlite-vec)
  services/  bin/  logs/  state.json  installed.json        (ports, pids, packages)
  models/    model cache — per-user service home, inference-capable nodes only
  spaces/    manifests only — pointers to user-chosen shared folders
```

- `clouds/` holds one directory per cloud this node belongs to: the cloud record, the Master-signed topology (including the active shared peer API key), this device's control-plane key and lease, and a reference to the Master key (never the key itself). The topology is secret-bearing despite being signed and must not be published to the public discovery directory. The private control-plane key is held by the service and is never included in the topology.
- `profiles/` holds one directory per Merka-native profile on this node: private agent memory, chat history, indexes, and that profile's temporary OS-account UUID/API-like identifier. No database or private context is shared across profiles.
- Each local SQLite database gets its own unique encryption key, generated on the device during cloud creation or enrollment. The key is stored separately from SQLite in secure OS storage or a hardware-backed enclave where available and usable without prompting. Otherwise, a plaintext key file is kept under the active OS user's Merka service home with restrictive permissions and an enrollment warning. This fallback does not protect against malware running as that OS user or an OS administrator.
- `services/bin/` holds the installed service programs and any service-managed runtime dependencies. The Bun runtime may be managed there or supplied separately; its distribution is not yet decided.
- `services/installed.json` records installed managed package versions and verified asset digests. The Tauri first-install gate currently records `agent-core` only; no installed-version reconciliation is implemented yet.
- The Tauri app and its paired service carry a versioned, deployment-package Tauri-to-service IPC key in their respective packages. The service accepts at most the current and two previous key generations during supported updates. This key is not stored with cloud credentials in `clouds/` and is distinct from the shared peer API key, device key, and lease.
- In the default per-user mode, `services/` also holds runtime state for the app-managed `agent-core` and its `inference-service` and `memory-service` subprocesses (such as fixed TCP ports, IPC endpoints, and PIDs), and their logs. The exact executable and state formats remain to be designed.
- Keep `agent-core` on TCP port `13338` and `inference-service` on `13339` on every node. The fixed ports are an intentional mesh-discovery and cloud-state stability assumption; do not silently fall back to dynamic ports in this iteration. Only one runtime may own these node ports at a time. If a second OS user starts Desktop while the first user's session remains active, Desktop must detect a Merka-owned port conflict and warn rather than launching a competing agent. Apply the same rule to simultaneous macOS sessions created by Fast User Switching. Dynamic per-user endpoint allocation and discovery are deferred.
- `agent-core` starts and supervises `memory-service` as a child process. The memory service should use per-OS-user IPC to communicate with `agent-core`, not a fixed TCP port. Its current `127.0.0.1:3002` health-only listener is transitional; the cross-platform IPC transport remains to be implemented. `inference-service` remains a separate managed process on port `13339`.
- `models/` is the model cache for this service home. Initial desktop inference targets GGUF; other formats require a supported engine and separate design (see §4).
- `spaces/` holds manifests only — pointers to user-chosen shared folders, never copies of their contents.

## 3. Privacy on a shared computer

The per-OS-user home supports the safety rules in `desktop-first-setup.md` §3, but its location alone does not guarantee privacy. Installers and services must enforce appropriate OS permissions on credentials, private agent memory, chat history, and indexes, and must not share tokens or databases across profiles. Each OS account has its own Merka service home; a shared location or permissive access controls can break this boundary.

Profiles are Merka-native and managed by the cloud (`security.md` §2 and §4); enrollment may use phone pairing or a desktop-first flow. Each OS user's Merka home generates a temporary UUID/API-like identifier. A root mobile or desktop authority captures that identifier on the selected Merka profile. The signed topology and shared peer API key authorize routine peer traffic; the device key and lease authenticate requests to the Master. An OS-protected local context enforces the user boundary, and the UUID is only a profile association, not a credential. It must not be inferred from a username or OS account name, and local OS login alone must not silently enroll a person into a cloud.

## 4. Models and inference

Models live only on inference-capable devices. Within one OS user's service home, `models/` is shared by that user's Merka services and local contexts; per-profile copies of multi-GB files are wasteful. There are no per-profile cloud grants for model use. OS permissions govern direct file access. Sharing one physical cache across OS-user homes is not specified.

The planned Merka-curated static catalog provides pinned model recommendations and hardware guidance. Selection and verified downloads are service responsibilities, not Tauri responsibilities; the model manifest records the artifact revision and digest. An installed verified compatible model can run offline. See [local model management](local-model-management.md) for catalog trust and acquisition details.

Devices without local inference may reach AI remotely over the Tailnet to an authorized inference-capable Merka node. OpenRouter is the initial external-provider fallback. It must remain disabled until explicitly configured in Desktop Settings with a provider API key, automatic-fallback opt-in, a positive monthly spending cap, and a per-request token limit; the default spending cap is $0. `agent-core` stores the API key in the active OS user's secure credential store and enforces the configured limits. The key and usage records are local to that service home and must not enter the topology, Yjs state, logs, or backups. See [local model management](local-model-management.md) for routing and limit rules; do not silently send data to an external provider.

## 5. Backup

Pure B's visible folder makes backup easy to find — and easy to get wrong. Three rules:

1. **Back up databases consistently.** Use SQLite's backup API or capture a consistent snapshot with writers stopped; include any required WAL alongside the database, or checkpoint it on clean shutdown before copying. Copying a live database and its WAL separately does not guarantee a consistent backup.
2. **Exclude `models/` and `services/logs/` from routine backup and sync.** Models are multi-GB and re-downloadable; back up a `models/manifest.json` (model id, revision, hash) instead of the weights. Same for logs.
3. **Do not assume a database backup is restorable without its key.** SQLite keys are unique to each local database and device; secure OS storage may make a key non-exportable. Backup and recovery of those keys need a separate design. Do not copy a plaintext fallback key into ordinary sync or backup without explicitly addressing its exposure.

Externalizing models is a future option, not an exception to the service-home rule in §1. It requires a separate design for paths, permissions, integrity, and shared access.

## 6. Tauri app and background services

The separately installed Tauri app is the setup and coordination control plane, not the cloud service or the host of the service processes.

- **Separate installation and detection.** The platform installs the Tauri app in its normal location. In **Bootstrap mode**, the app checks the active OS user's files, service installation and registration, distinguishing missing, stopped, unavailable, damaged and running services. Its initial native startup gate checks `services/bin/agent-core[.exe]`; if missing, it asks before downloading the latest platform-matched release to the fixed per-user service home and reports progress. It checks the bytes against GitHub's release API SHA-256 digest before activating the executable and records the installed version. Declining exits the desktop app. An existing executable is accepted without a network or freshness check. The current gate does not launch the service or detect all installation/health states. The interactive GitHub digest check is not a publisher signature and does not authorize unattended updates. Service and dependency downloads from the Internet are expected; exact packaging and delivery remain open and Git is not assumed to be required.
- **Default per-user lifecycle.** Each Desktop process starts `agent-core` under the active OS user's identity. The app keeps running in the system tray/menu bar when its main window is hidden and stops the agent tree on explicit Quit or user logoff. Work can continue during a locked, awake session; system sleep can pause it. A user-controlled login item may start Desktop at login. `agent-core` supervises `inference-service` and `memory-service`; the memory process communicates with its parent over per-user IPC. Merka's cross-platform indexing pipeline performs detailed content extraction and LLM-driven analysis of text and images; video indexing analyzes an image frame sampled every 10 seconds. A separate file-indexing and search architecture document will define extraction, indexing, retrieval, and lifecycle details.
- **Post-MVP system-service lifecycle.** Machine-wide service installation and elevation are scheduled for a post-MVP release and are not part of MVP setup. If introduced, installation will require explicit Desktop choice and OS administrative approval; it will replace the per-user agent runtime and may continue after logout. Administrative installation alone does not authorize access to every user's private files: each user must explicitly approve their selected profile roots, recorded in service-owned, ACL-protected local configuration without retaining a user logon token. Shared/device-wide roots require distinct explicit scope. Consent does not bypass OS access controls, EFS or user-protected encryption keys, or macOS TCC; inaccessible sources must be reported, not bypassed. A privileged service must execute verified binaries and read configuration from protected machine locations, not a user-writable service home. Child processes inherit the service identity unless explicitly launched under a restricted identity; do not assume memory or inference workers are less privileged. OS-specific service identity, file/TCC permissions, IPC and recovery remain unimplemented and must be designed and validated before a later release.
- **App responsibilities.** Bootstrap mode guides service installation, recovery and updates. On first setup, install and verify `agent-core` first; it is the required local coordinator, while `inference-service` and `memory-service` are its managed subprocesses. Once a compatible, authorized runtime is available, **Workspace mode** displays its service-delivered cloud setup and operational flows, including the applicable steps in `desktop-first-setup.md` §4; cloud operations and credential storage remain in Merka services. Bootstrap manages the desktop shell and agent lifecycle; `agent-core` will track and reconcile versions of its approved managed services and future extensions in the background. Transitions require verified local state and compatibility; prompt to update the service or, if required by a newer service, the desktop app. Lifecycle operations require narrow, authenticated local IPC; loopback access alone is not authentication. Updates must be authorized, integrity-verified, and recoverable. Exact IPC, compatibility and health contracts remain open; the first release artifacts are defined in [ADR 0002](../decisions/0002-release-artifacts.md).
- **Removal.** The service removal flow must offer to stop and unregister the background services and clearly distinguish removing programs from retaining or deleting user data. Platform or store uninstallers may not support interactive prompts, so a supported cleanup path must be designed rather than relying solely on an uninstall prompt.

## 7. Owner-key recovery

Deferred to `security.md` §6 (Authority Key Custody & Device Recovery). Mobile-first is recommended, but desktop-first authority creation is supported; desktop custody, handover and recovery still require design. This document does not invent a recovery story.

## 8. What this settles, and what remains open

Settled here:

- File layout: Pure B, `~/merka/` under each OS user's profile for the Bun components; the Tauri app is installed separately using platform conventions.
- Profiles: Merka-native, cloud-managed trust chain; optional OS-account association at first install.
- Models: inference-capable devices only, shared cache within each service home, Tailnet remote inference; OpenRouter is the external fallback only when explicitly configured, otherwise there is no external fallback.
- Desktop app: detects and guides installation of the active user's Bun components, then coordinates their lifecycle.
- Runtime: one app-managed per-user `agent-core` with two supervised subprocesses is the MVP baseline; machine-wide system-service elevation is scheduled post-MVP.
- Ports and local IPC: fixed node ports `13338` for `agent-core` and `13339` for `inference-service`; `memory-service` uses per-user IPC. Concurrent user sessions that contend for the fixed ports receive a warning; dynamic ports are deferred.

Still open (from `desktop-first-setup.md` §5):

- Decision #4: the shared-data model — selected folders, Merka-managed libraries, or both.
- Decision #5: exact Owner-key recovery guarantees (see §7).
- Decision #6: the exact local IPC and process-supervision implementation across supported desktop OSes, including a verified port-conflict check and memory-service IPC.
- Post-MVP system-service design: machine-protected installation, OS-specific privilege boundary, durable per-user consent records, file-access permissions, and recovery flow.
- Decision #7: whether the Tauri shell meets UI, accessibility, packaging, update, and native-inference requirements.
- Bun runtime and service dependency packaging, delivery, and registration on each desktop OS.
- Service cleanup and data-retention options across platform and store uninstall flows.
- In-account profile switching (multiple people switching profiles within one OS account) is deferred, not rejected.

## References

- `desktop-first-setup.md` — shared-computer identity model (§3), 7-step setup flow (§4), open decisions (§5)
- `security.md` — trust hierarchy (§2), leased device credentials and desktop storage (§3), member profiles (§4), authority key custody and device recovery (§6)
