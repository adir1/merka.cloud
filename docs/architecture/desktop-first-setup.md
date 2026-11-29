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

The desktop shell is a local configurator and lifecycle manager, not a second implementation of `agent-core`. It is installed in the platform's normal application location, separately from the active OS user's Bun components in `~/merka/` (or `%USERPROFILE%\merka\` on Windows); see the [file layout](file-layout.md). It should ensure services are available to the intended OS-user profiles and coordinate integrity-checked updates to itself and those services. Extension management is a future capability and needs its own trust and permission model. Keep orchestration, indexing, and inference in their existing processes. The UI must not receive general filesystem or shell access; native commands should be narrow, validated operations. Lifecycle operations need an authenticated local IPC contract (for example, per-OS-user named pipes or Unix-domain sockets with OS permissions). Loopback-only binding alone must not be treated as authentication for that contract.

### Desktop modes and transitions

- **Bootstrap mode** is bundled with the Tauri app and can start without Merka services. Initial installation and repair are expected to use the Internet to download Merka services and dependencies separately from the app. When offline or a download fails, show the limitation and allow retry without claiming completion. Verify the origin and integrity of downloaded artifacts, prompt before changes, and preserve a recoverable previous installation where one exists if an update fails.
- **Workspace mode** displays complete UI flows served by the active user's `agent-core`, not only calls to fixed REST APIs. Service credentials and cloud operations remain in Merka services. The desktop bundle may contain shell/recovery assets; workspace assets can be cached, but bundled assets and service-served content do not automatically share an origin or cache. Define versioning and offline behavior before relying on cached workspace content.
- **On launch and recovery**, check the active user's service files and registration, running state and compatibility; do not infer installation from reachability alone. Distinguish missing, stopped, unavailable, damaged and incompatible states, and prompt the user before install, start, repair or update. Preserve user data and safely retained progress on interruption.
- **Compatibility** is negotiated between the shell and service. If the service is too old, offer its update; if the service requires a newer shell, explicitly prompt for a desktop app upgrade. Until compatible, remain in or return to Bootstrap mode with a useful recovery path; never silently downgrade either component.
- **Service lifetime:** `agent-core` is a background service, independent of the app window. Closing the desktop app does not stop it or its managed subprocesses: other authorized devices in the Merka cloud may still access it. Network exposure is limited to loopback and intended Merka cloud interfaces, subject to cloud authorization.

The intended local model treats the Tauri UI and the Merka service for the same OS-user context as cooperating components. The service retains long-term cloud credentials and serves the Workspace UI over loopback; a short-lived browser/WebView session credential is distinct from those credentials. Loopback reachability alone does not establish which OS user or process made a request, so the per-user boundary and local lifecycle operations use narrow authenticated IPC. App or web content must not acquire general native privileges.

The current scaffold starts only the bundled Bootstrap preview (`src/main.ts` and `src/bootstrap.ts` in `apps/desktop`). The preview cannot detect installation state, install or repair services, create or join clouds, or open Workspace. Its dashboard is not the future service-delivered Workspace dashboard.

### Local models

Workspace will offer service-delivered model selection and management. `agent-core` will evaluate a Merka-curated static website catalog against local hardware, coordinate approved downloads and route inference to the isolated local `inference-service`. Model weights stay in the active OS user's service home; the Tauri shell does not manage or execute them. An installed verified model should remain usable offline, while new downloads require connectivity or another verified acquisition path. Show the execution location and obtain the appropriate approval before using a remote device or external provider. See [local model management](local-model-management.md) for catalog provenance, hardware estimates, integrity and lifecycle requirements.

### Hybrid identity and Workspace session

- **Device and person are distinct.** Merka's device key and authority-signed lease establish the node's cloud membership. An OS-protected local user context maps to an explicitly approved cloud-local member profile; an OS account or UUID alone is not cloud enrollment. Retain the existing Tailnet and `tailscale whois` checks for pairing and renewal in [security architecture](security.md) §3.
- **Local handoff.** The native desktop component establishes the active user's context with the service over an OS-protected IPC channel, then requests a short-lived session for the service-delivered Workspace UI. Unix-domain sockets with peer credentials on macOS/Linux and restricted named pipes on Windows are candidates. Verify both caller and service, bind the session to the approved profile, and design a one-time bootstrap exchange that does not put secrets in URLs or logs. The exact handoff and platform behavior remain to be validated.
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
| **Cloud-local member profile** | A principal managed by one Merka cloud, with cloud-scoped identity and grants. It is associated with an OS account through a UUID/API-like identifier generated under that OS user's Merka home. |
| **Agent process** | A process acting for a specific profile, with only that profile's grants and data scope. |
| **Data space** | A private or explicitly shared collection with defined members and actions. |

For the family desktop example, father, mother, and child should be able to use one enrolled node without each having to create a Tailnet or portal account. Each person's local session should map explicitly to a profile managed by that family cloud. A single shared Tailnet connection can provide network reachability, while the cloud's own signed membership policy decides which profile can use which service or data.

Start with these safety rules:

- Run file-reading agents under the OS account whose access they represent. Do not start with a privileged machine-wide agent that can read every home directory.
- Keep profile credentials, private agent memory, chat history, and indexes in OS-user-private storage. Do not reuse a shared token or database across profiles.
- Treat shared folders or libraries as explicit shared data spaces. Membership and actions are granted deliberately; a file being on the same computer does not make it family-shared.
- Apply source permissions to derived material too. Embeddings, thumbnails, summaries, and search snippets must not reveal content to a profile that cannot read the source.
- Preserve OS access controls as a lower bound. Merka grants cannot make a process read files the OS account cannot access.
- Make the acting profile visible in the UI and record the profile, node, action, scope, and policy version in security-relevant audit events.

One node-level network identity may serve several cloud-local profiles, but the node's network membership must not silently confer Owner authority or access to every profile's data. Conversely, a local OS login alone must not silently enroll a person into a cloud.

## 4. Desktop-first setup flow to design

1. **Start in the active OS account.** Explain that the computer is a node and this OS account is the initial local session. Do not scan every account's home directory.
2. **Create or join a cloud.** Mobile-first authority custody is recommended, but desktop-first creation is supported. Generate the authority key locally through the selected custody flow; publish a signed public directory record without portal login. Offer phone pairing where applicable. A cloud invitation is issued and accepted cryptographically by cloud members, not by portal accounts. Desktop authority custody and recovery are not yet specified or implemented.
3. **Enroll the computer.** Bind a node key to the cloud and configure Tailnet connectivity. For an additional device, retain the device-key possession challenge and exact authorized Tailnet identity verification required by `security.md` §3. Tailnet setup is not a requirement that every local family member authenticate separately.
4. **Map people to local profiles.** Generate a unique temporary UUID/API-like identifier in each OS user's Merka home. Have a root mobile or desktop authority capture it on the selected Merka profile. The association is explicit and revocable. Never auto-enroll based on OS account name or network presence.
5. **Choose content scopes.** Offer per-profile folders and separately selected shared locations. Show which profiles and agents can access each scope before indexing starts.
6. **Choose local capabilities.** Explain indexing, local inference, remote inference, sync, and their data-flow boundaries before enabling them. Once services are available, offer a hardware-aware model recommendation and show source, license, resource estimates and required download approval; defer model selection if necessary.
7. **Verify and audit.** Show enrolled node/profile relationships, shared grants, active services, and recent security actions. Support removing a profile's access without revoking the whole computer's node identity.

The exact Owner-key bootstrap matters on every platform: the cloud authority key is generated locally and never sent to the directory. Secure storage, export, backup, recovery, and transfer between devices still need a cross-platform design.

## 5. Decisions still needed

1. ~~Is a local Merka profile always tied to an OS account, or can multiple people switch profiles within one OS account?~~ **Settled:** Separate OS accounts receive separate temporary UUID/API-like identifiers captured on their Merka profiles. In-account profile switching is deferred.
2. ~~How can an Owner invite a child or family member who has no Tailnet identity, and what credential identifies that profile locally?~~ **Settled:** A root authority associates the OS user's UUID/API-like identifier with a Merka profile. The identifier is not a security credential; the device lease authorizes the node and the OS-protected local context enforces the user boundary.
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
