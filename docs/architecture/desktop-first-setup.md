# Desktop-first setup and shared-computer model

- **Status:** Tauri 2 and the Bootstrap and Workspace mode names are selected for the desktop prototype in `apps/desktop`; service lifecycle, delivery, and shared-computer identity details remain to be designed and implemented.
- **Scope:** A cross-platform desktop client and first-run experience, including computers used by multiple people.

This proposal makes desktop a first-class setup path alongside mobile. It does not replace the local services, cloud identity, or explicit enrollment requirements in the current security design.

## 1. Fit with the current design

The product goal is clear: connect personal, family, and small-business devices; retain clear identity and access boundaries; and let agents find relevant information where it lives. The repository does not yet define the operational rules needed to deliver that goal on a shared computer.

- The root README describes mobile as an Expo scaffold and the desktop app as an initial Tauri 2 scaffold; neither app has its planned profile or service lifecycle behavior yet.
- `AGENTS.md` describes a Tailnet-centered node with three Bun processes and a SvelteKit dashboard hosted by `agent-core`. It does not say how those processes behave when several OS accounts use the same machine.
- `security.md` now permits desktop-first cloud authority creation as well as the recommended mobile-first path. The authority key is generated locally and never sent to the public discovery directory; neither path requires portal login. Custody and recovery details still need a cross-platform design.

These are not conflicts with the high-level local-first goal, but they are real gaps for desktop-first onboarding. In particular, a Tailnet identity or node is not a safe substitute for the person currently signed in to Windows, macOS, or Linux. Merka must authenticate and authorize local people independently of network reachability.

## 2. Desktop prototype and stack

**Prototype target:** `apps/desktop`, using Tauri 2 as a thin native shell and a TypeScript UI. The scaffold establishes Tauri 2 as the desktop prototype direction; it does not settle the broader identity, authorization, packaging, or update design. The existing `@merka/core` protocol types should be reused where the desktop UI needs shared contracts.

| Candidate | Strengths for Merka | Costs and risks |
| --- | --- | --- |
| **Tauri 2** | Small native shell; Rust host can expose narrowly scoped commands; supports Windows, macOS, and Linux; can package external sidecar processes. | Uses the system WebView (WebView2, WKWebView, or WebKitGTK), so rendering and available web APIs differ. Native packaging, signing, WebView prerequisites, and Bun/native inference sidecars need prototypes on all three OSes. |
| **Electron** | Bundled Chromium gives a more consistent renderer and a mature desktop ecosystem. Main/renderer process separation can support a strong privilege boundary when configured correctly. | Bundles Chromium and Node.js, increasing runtime and distribution footprint; privileged IPC still needs careful design and a small API surface. |

Tauri is the selected first experiment for the stated efficiency goal and keeps privileged operations in a small native host. Electron remains a fallback if WebView variation or required integrations outweigh the size and runtime costs. Validate the choice with a vertical slice rather than assumptions based on framework marketing.

The desktop shell is a local configurator and lifecycle manager, not a second implementation of `agent-core`. It is installed in the platform's normal application location, separately from the active OS user's Bun components in `~/merka/` (or `%USERPROFILE%\merka\` on Windows); see the [file layout](file-layout.md). On first setup, Bootstrap checks the fixed per-user agent path before showing the Dashboard. If absent, it prompts before downloading the latest matching Windows or macOS `agent-core` release asset; declining exits. The interactive bootstrap verifies the downloaded bytes against the SHA-256 digest returned by GitHub's release API and records the installed version. This is host-provided integrity metadata, not a publisher signature; unattended updates remain disabled until signed release metadata and a verifier are implemented. The shell manages its own and `agent-core`'s lifecycle; `agent-core` manages its subprocesses and will own background version reconciliation for approved services and extensions. Extension management is a future capability and needs its own trust and permission model. Keep orchestration, indexing, and inference in their existing processes. The UI must not receive general filesystem or shell access; native commands should be narrow, validated operations. Lifecycle operations need an authenticated local IPC contract (for example, per-OS-user named pipes or Unix-domain sockets with OS permissions). Loopback-only binding alone must not be treated as authentication for that contract. The initial package set and release contract are recorded in [ADR 0002](../decisions/0002-release-artifacts.md).

### Desktop modes and transitions

- **Bootstrap mode** is bundled with the Tauri app and can start without Merka services. Initial installation and repair are expected to use the Internet to download Merka services and dependencies separately from the app. When offline or a download fails, show the limitation and allow retry without claiming completion. Verify the origin and integrity of downloaded artifacts, prompt before changes, and preserve a recoverable previous installation where one exists if an update fails.
- **Workspace mode** displays complete UI flows served by the active user's `agent-core`, not only calls to fixed REST APIs. Service credentials and cloud operations remain in Merka services. The desktop bundle may contain shell/recovery assets; workspace assets can be cached, but bundled assets and service-served content do not automatically share an origin or cache. Define versioning and offline behavior before relying on cached workspace content.
- **On launch and recovery**, check the active user's service files and registration, running state, topology version and device-lease status; do not infer installation from reachability alone. Distinguish missing, stopped, unavailable, damaged, incompatible and stale-topology states, and prompt the user before install, start, repair or update. After `OLD_TOPOLOGY`, first request the current signed topology from a peer if the one-hour refresh window is active and the shared peer key is unchanged; this exception is for topology refresh only. Otherwise contact the Master directly. If the lease has expired and Master recovery is required but unavailable, retry hourly for up to 72 hours; the expired lease permits only a signed request for the current topology and renewal of that device's lease. Show the remaining grace time, latest attempt and recovery instructions whenever the local device UI is accessed. If recovery does not succeed by the deadline, the service self-detaches and removes only Merka-managed data for that cloud. Lease expiry alone does not stop peer communication under a topology that peers still accept; original user files and other clouds' data remain untouched. Explain the grace period and self-detach during enrollment.
- **Compatibility** is negotiated between the shell and service. If the service is too old, offer its update; if the service requires a newer shell, explicitly prompt for a desktop app upgrade. Until compatible, remain in or return to Bootstrap mode with a useful recovery path; never silently downgrade either component.
- **Service lifetime:** `agent-core` is a background service, independent of the app window. Closing the desktop app does not stop it or its managed subprocesses: other authorized devices in the Merka cloud may still access it. Network exposure is limited to loopback and intended Merka cloud interfaces, subject to cloud authorization.
- **Node and service status:** The Workspace dashboard shows the Yjs-replicated device timestamp with the three-minute freshness threshold, while distinguishing this device's local mesh isolation and individual service readiness. Cloud-wide searches must identify unavailable nodes or capabilities and report partial results. See [device status tracking](device-status-tracking.md).

The intended local model treats the Tauri UI and the Merka service for the same OS-user context as cooperating components. The service retains the topology, shared peer API key, device key and lease and serves the Workspace UI over loopback; a short-lived browser/WebView session credential is distinct from those credentials. The shared peer key and device key must never be exposed to the UI. Loopback reachability alone does not establish which OS user or process made a request, so the per-user boundary and local lifecycle operations use narrow authenticated IPC. App or web content must not acquire general native privileges.

The current scaffold starts only the bundled Bootstrap preview (`src/main.ts` and `src/bootstrap.ts` in `apps/desktop`). The preview cannot detect installation state, install or repair services, create or join clouds, or open Workspace. Its dashboard is not the future service-delivered Workspace dashboard.

### Local models

Workspace will offer service-delivered model selection and management. `agent-core` will evaluate a Merka-curated static website catalog against local hardware, coordinate approved downloads and route inference to the isolated local `inference-service`. Model weights stay in the active OS user's service home; the Tauri shell does not manage or execute them. An installed verified model should remain usable offline, while new downloads require connectivity or another verified acquisition path. Show the execution location and obtain the appropriate approval before using a remote device or external provider. See [local model management](local-model-management.md) for catalog provenance, hardware estimates, integrity and lifecycle requirements.

### Hybrid identity and Workspace session

- **Device and person are distinct.** The Master-signed topology and shared peer API key authorize routine cloud peer traffic; individual devices are intentionally not distinguishable on that path. A device key and authority-signed lease authenticate its requests to the Master, including topology retrieval and OS-profile association requests. A Master-approved association maps the OS-user context to a Merka profile; this selects local context without adding cloud-side profile permissions. Retain the existing Tailnet and `tailscale whois` checks for pairing and renewal in [security architecture](security.md) §3.
- **Local handoff.** The Tauri app and its paired Merka service use a versioned deployment-package key over a per-user OS-protected IPC channel. The service accepts the current and two preceding key generations to handle supported update skew. The Tauri app orchestrates service updates and verifies publisher-signed release metadata independently of this IPC key. The handoff selects the Merka profile already associated by the Master with the active OS-user profile; no extra profile authorization or login is required. The native component then requests a short-lived Workspace session. The renderer never receives the IPC key, device key, or authority key; bootstrap credentials are one-time, short-lived, and not placed in URLs or logs. An official Merka CLI must be explicitly packaged with an accepted key generation. This deployment key is not a defense against compromise of the same OS user.
- **No ordinary extra login.** A person already using an authorized OS account does not need an additional Merka PIN or password for ordinary local Workspace use. Apple, Windows and Google device authentication or passkeys may support sensitive approvals; Linux has local OS identities without an online provider and can use supported OS authentication. A separate Merka-managed password is only an optional fallback if a distinct login is needed, with its recovery and protection designed first. Do not make a vendor account a prerequisite.
- **Browser protection.** Require an authorized session, validate expected hosts and origins, protect state-changing requests against CSRF, restrict CORS, check WebSocket origins, avoid state-changing GETs, and mitigate DNS rebinding, untrusted navigation and XSS. These checks complement rather than replace local OS-user authentication. An untrusted website must not obtain a session merely by navigating to the local service.
- **Limits and remote access.** OS-protected IPC separates different OS users but does not reliably distinguish a rogue process running as the same user. A remote device or browser requires its own authorized device and user context; it cannot inherit a local OS session simply because it can reach the service. Define remote session establishment separately. Closing the Tauri app must not terminate the underlying services.

These are design requirements and candidates, not implemented authentication. See [security architecture](security.md) §7.1 for browser threats, session requirements and residual risks.

Before treating the stack as production-ready, prototype installation and upgrades, sidecar startup/shutdown, service recovery after UI exit, file-picker grants, local IPC authorization, and inference packaging on Windows, macOS, and Linux. GPU-enabled inference may have different support and distribution requirements from the desktop shell.

## 3. Identity and data boundaries on a shared computer

Keep these concepts distinct; they are related, but they are not interchangeable:

| Concept | Meaning |
| --- | --- |
| **Node** | The enrolled computer and its device key. Multiple local people may use one node. |
| **OS account/session** | The operating-system security principal whose filesystem permissions and login session apply to a process. |
| **Cloud-local member profile** | A Merka identity/context record associated with an OS account through a UUID/API-like identifier generated under that user's Merka home. It has no cloud-side roles or permission grants. |
| **Agent process** | A process operating within the active OS-user context and that user's filesystem permissions. |
| **Data space** | Local user data or content deliberately selected for cloud-wide operations; access is not partitioned by Merka-profile grants. |

For the family desktop example, family members can use one enrolled node without each having to create a Tailnet or portal account. Each person's OS-user profile is associated with a Merka profile after Master approval. All profiles on an enrolled node have the same cloud-level access; the association selects local context and does not grant or restrict cloud services or data.

Start with these safety rules:

- Run file-reading agents under the OS account whose access they represent. Do not start with a privileged machine-wide agent that can read every home directory.
- Keep private agent memory, chat history, indexes, and local association data in OS-user-private storage. Do not reuse a local session token or database across OS users.
- Treat source selection as an explicit choice about which files may be indexed or used by cloud-wide operations; do not model per-profile membership or action grants.
- Apply source permissions to derived material too. Embeddings, thumbnails, summaries, and search snippets must not reveal content to an OS user or process that cannot read the source.
- Preserve OS access controls as a lower bound. Merka services cannot make a process read files the OS account cannot access.
- Make the associated profile visible in the UI and record profile, OS-user context, node, and action in security-relevant audit events.

One node-level network identity may serve several local profiles. Device membership gives the node cloud-level access; the OS profile association only selects local context and does not confer Owner authority. Conversely, a local OS login alone must not silently enroll a person into a cloud.

## 4. Desktop-first setup flow to design

1. **Start in the active OS account.** Explain that the computer is a node and this OS account is the initial local session. Do not scan every account's home directory.
2. **Create or join a cloud.** Mobile-first authority custody is recommended, but desktop-first creation is supported. Generate the authority key locally through the selected custody flow; publish a signed public directory record without portal login. Offer phone pairing where applicable. A cloud invitation is issued and accepted cryptographically by cloud members, not by portal accounts. Desktop authority custody and recovery are not yet specified or implemented.
3. **Enroll the computer.** Bind a node key to the cloud and configure Tailnet connectivity. For an additional device, retain the device-key possession challenge and exact authorized Tailnet identity verification required by `security.md` §3. Tailnet setup is not a requirement that every local family member authenticate separately.
4. **Map people to local profiles.** Generate a unique temporary UUID/API-like identifier in each OS user's Merka home. Have a root mobile or desktop authority capture it on the selected Merka profile. The association is explicit and revocable. Never auto-enroll based on OS account name or network presence.
5. **Choose content sources.** Let the active OS user select local folders for indexing and explicitly identify content intended for cloud-wide operations. These are source-selection choices, not per-profile permissions; OS filesystem permissions remain authoritative.
6. **Choose local capabilities.** Explain indexing, local inference, remote inference, sync, and their data-flow boundaries before enabling them. During enrollment, disclose whether local SQLite keys can be kept in secure OS storage or must use the plaintext fallback, and explain the 72-hour stale-topology recovery grace and self-detach behavior. Once services are available, offer a hardware-aware model recommendation and show source, license, resource estimates and required download approval; defer model selection if necessary.
7. **Verify and audit.** Show enrolled nodes, Master-approved OS-profile associations, active services, and recent security actions. Support changing or removing an association without revoking the whole computer's node identity.

The exact Owner-key bootstrap matters on every platform: the cloud authority key is generated locally and never sent to the directory. Secure storage, export, backup, recovery, and transfer between devices still need a cross-platform design.

## 5. Decisions still needed

1. ~~Is a local Merka profile always tied to an OS account, or can multiple people switch profiles within one OS account?~~ **Settled:** Separate OS accounts receive separate temporary UUID/API-like identifiers captured on their Merka profiles. In-account profile switching is deferred.
2. ~~How can an Owner invite a child or family member who has no Tailnet identity, and what credential identifies that profile locally?~~ **Settled:** A root authority associates the OS user's UUID/API-like identifier with a Merka profile. The identifier is not a security credential; the signed topology and shared peer API key authorize routine cloud traffic, while the OS-protected local context enforces the user boundary.
3. Should local services run once per OS login, or should a small machine service broker requests to per-user workers? The safer initial default is per-user workers; a privileged shared daemon needs a separate threat model.
4. What is the shared-data model: selected folders, Merka-managed libraries, or both? How are membership changes and offline revocation enforced?
5. How are desktop authority keys protected, recovered and handed over between desktop and mobile devices, and what exact recovery guarantees apply?
6. Which local IPC, browser-session bootstrap, platform approval and process-supervision design works consistently across all three desktop OSes? How are remote browser sessions authorized separately?
7. Does the proposed Tauri shell meet UI consistency, accessibility, packaging, update, and native inference requirements?

These decisions should be settled before making the desktop onboarding flow or the current three-process-per-node topology normative for multi-user computers.

## References

- [Tauri 2 WebView versions](https://v2.tauri.app/reference/webview-versions/)
- [Tauri 2 capabilities and permissions](https://v2.tauri.app/security/capabilities/)
- [Tauri 2 sidecars](https://v2.tauri.app/develop/sidecar/)
- [Electron security](https://www.electronjs.org/docs/latest/tutorial/security)
- [Tailscale identity](https://tailscale.com/kb/1206/identity/)
