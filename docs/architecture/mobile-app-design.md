# Mobile app design

- **Status:** Initial product and interaction proposal, not an implementation specification or an approved change to the security architecture.
- **Scope:** An open-source iOS and Android MVP for a cloud Owner using a phone as the primary authority and as a client of their Merka cloud.
- **Sources:** [Security architecture](security.md), [platform overview](platform-overview.md), [desktop-first setup](desktop-first-setup.md), [ADR 0001](../decisions/0001-monorepo-foundation.md), the [mobile scaffold](../../apps/mobile/README.md), and the [approved cross-platform style guide](../design/style-guide.md). The guide's exact values are starting points, not a finalized brand palette.

## What is established

- Merka is local-first: files remain on their devices, under their OS permissions. Device membership governs cloud-level access, while the Master-approved OS-profile association selects local user context; Tailnet provides connectivity, not Merka authorization.
- Mobile-first authority custody is recommended, and desktop-first cloud creation is also supported. When the phone holds the Cloud Authority, it signs cloud genesis, device leases, topology changes and profile-association records with Owner confirmation and device authentication as specified in the security architecture. Hardware-backed custody, algorithms, backup and recovery need validation on each platform.
- Pairing requires proof of possession of the device key and an exact match against an authorized Tailnet identity in the same session. A QR code alone is not proof. Failure or unavailable verification leaves enrollment pending.
- A desktop OS-user profile must be explicitly associated with a Merka profile by Master approval. This selects local context and does not create per-profile permissions or grants.
- Device leases default to 30 days, with renewal beginning seven days before expiry in an available app session. Leases authenticate requests to the Master; routine peer RPC instead uses the shared API key in the signed topology and has no per-device attribution. Revocation takes effect as peers receive the new topology and key. A partitioned group on an older topology may continue to communicate until it updates; lease expiry alone does not stop peer RPC under an accepted topology. If a stale-topology device's lease has expired and the Master is unavailable, the device gets a 72-hour recovery grace with hourly refresh-only attempts and a local UI warning before self-detaching. Tailnet removal is a separate follow-up.
- The portal is a public discovery directory, not an account provider or policy authority. Cloud administration requires no portal login.
- Directory registration is optional and separate from cloud creation. A cloud without a public directory record remains usable among its securely enrolled devices; an authorized Owner can later register it from Desktop or a mobile app.
- The mobile app is an Expo development-build scaffold with React Native and `llama.rn`; it does not yet implement enrollment, networking, sync, model lifecycle or inference. `@merka/core` contains preliminary types, not finalized transport or authorization contracts.
- Future mobile on-device inference should use the shared [Merka-curated model catalog and local selection design](local-model-management.md), adapted to mobile hardware, storage, runtime and lifecycle rather than the desktop process topology. Local model downloads and inference remain deferred from the MVP below.

## MVP proposal

The first useful release should let an Owner create a cloud on a phone, enroll one desktop, ask the connected agent a text question, and review or revoke access without a hosted Merka account. This is a proposed vertical slice, not a claim that the necessary services exist. It should work with self-hosted, open-source components and must not depend on paid inference or a proprietary hosted backend. Tailnet and platform dependencies still need an explicit open-source distribution and self-hosting review.

| Include in the first usable slice | Defer |
| --- | --- |
| Cloud creation and explicit recovery readiness; one verified desktop pairing; a device list and revocation | Automatic device discovery, multi-cloud federation and sophisticated member administration |
| Text conversation with an authorized reachable agent, and clear connection/error states | Voice, background conversations, attachments and local model downloads/inference |
| Review and approve device enrollment and OS-profile association requests | A general profile-permission or policy editor, or extension marketplace |
| Basic source/device attribution when available and truthful partial/unavailable results | Advanced search, full file browsing, indexing configuration and audit analytics |
| Accessible iOS/Android UI and an app-session-based refresh | Push delivery, silent signing and background availability guarantees |

This slice depends on the security protocols, node transport, signed topology/profile-association records and agent endpoints being designed and implemented first. In particular, a mock conversation or mock pairing must be visibly labeled as a prototype and must never issue real authority credentials. Do not ship a reduced-verification pairing or pretend recovery works to meet the MVP.

## Navigation and screen sketches

These are interaction proposals, applying the approved guide below. Use a single cloud context prominently and expose the Owner/authority status without equating a device with a person. Four primary destinations avoid making device administration the only purpose of the app:

1. **Home** — cloud name, connection status, a short action list (pending approvals, renewal or recovery attention), and a primary route to the agent. Empty state explains how to add the first device.
2. **Ask** — text conversation, current connection/agent target, composer and response attribution. Show when the target is unreachable, a response is incomplete, or a request failed; do not imply that missing nodes were searched. A draft can remain on the device, but sending while offline is disabled unless a safe queue is explicitly designed.
3. **Devices** — enrolled devices with last verified state and lease expiry, plus **Add device**. Detail shows capabilities, lease status, last known connectivity and **Revoke device**. Unknown connectivity is not removal.
4. **Activity** — pending device and profile-association requests and their outcomes. An association detail shows the requesting device, OS-user identifier, selected Merka profile, and exact association change before explicit **Approve** or **Reject** actions.

Cloud settings, recovery readiness and authority-device information are available from Home. Avoid destructive actions in primary navigation. Never show private snippets or derived summaries from a different local OS-user context.

### Mobile presentation

The approved direction is calm, spacious and welcoming: deep midnight surfaces with warm gold emphasis, restrained cool highlights and a subtle halo where useful. Avoid lime, clutter and enterprise-only or child-specific metaphors. For an initial dark mockup, the guide suggests background `#101318`, surface `#181C22`, primary text `#E7EAF0`, secondary text `#A2A8B2`, accent `#E9B95C`, and on-accent text `#172111`. These are candidate roles, not locked mobile tokens. The guide's `#292F38` decorative border is not sufficient as an essential control boundary; define and test control and focus colors separately. Semantic warning, success and error treatments and a light theme remain to be designed and contrast-tested.

Use readable platform sans-serif text with a clear hierarchy and comfortable spacing; technical identifiers may use monospace. Any expressive title type or layered clouds, celestial geometry and glow are optional decoration, especially for onboarding, not a background behind body copy. Respect different cultures and avoid mainstream religious symbols or suggesting preference for any belief. Every state has a text label, not just color or animation. Press feedback acknowledges input, not completion; motion must not delay interaction and should be reduced or removed when requested.

Proposed phone layouts, top to bottom:

| Screen | Main content and primary action |
| --- | --- |
| Welcome | Optional quiet sky illustration; “Your devices, your cloud”; brief local-first explanation; **Create a cloud** and **Join a cloud**. If joining is unavailable, identify it as not yet available rather than offering a nonfunctional action. |
| Home | Cloud name and authority status; labeled connection state; urgent recovery or approval card when applicable; **Ask your agent**; compact device summary. Persistent navigation sits within the safe area. |
| Ask | Target and connection status; scrollable conversation with labeled source and partial-result state when provided; multiline composer and **Send** above the keyboard. |
| Devices | **Add device**, then named device rows with a text status and lease expiry. Device detail keeps **Revoke device** separate from routine information. |
| Activity | Pending device-enrollment and profile-association requests; detail shows source, OS-user identifier, target Merka profile and exact association ahead of **Approve** and **Reject**, with sync status after signing. |

Use the guide's progressive disclosure as a proposal: show the essentials first and reveal technical IDs and verification evidence through labeled details, without concealing the exact association or device change, critical warnings or approval context. Basic/Intermediate/Advanced are presentation levels, not permissions; do not require a global level selector for the MVP.

## Key journeys and states

### First run

1. Explain local-first operation, the Master device's role and the separation between Merka and Tailnet. Offer **Create a cloud** and **Join a cloud**; joining as an additional phone is a later journey unless its verification and authority model are ready.
2. On creation, generate the authority key locally through a validated platform-specific path. Explain the effect of losing the device and show recovery readiness before completing setup. Never upload the private authority key to the directory. Offer **Skip optional Merka.cloud directory registration for now** as an unchecked-by-default checkbox; skipping does not block cloud creation or device enrollment, and later registration is available from the Desktop dashboard or an authorized Owner's mobile app.
3. Introduce the requirement for pre-approved recovery devices and quorum; until recovery is configured, show a persistent **Recovery not configured** warning and do not imply the cloud is recoverable. The exact bootstrap and recovery setup flow are unresolved, and a production MVP must resolve them before claiming safe recovery.
4. Offer to add a desktop, or continue to an honest empty Home. A directory publication failure is separate from local cloud creation: report the actual registration state and do not claim the cloud is discoverable until registration is confirmed.

### Add a desktop

1. Explain that the desktop must join the intended Tailnet first and display its enrollment QR. Ask for camera access only when scanning; provide a way to retry after denial. A manual pairing route requires the same security checks and is not assumed to exist.
2. Scan a request, establish a live pairing session and verify possession and the exact Tailnet node identity. While checking, show **Verifying**; on unavailable or failed verification, show **Not verified**, explain the next action and keep enrollment pending.
3. Show the verified node name, identity and requested capabilities. The Owner confirms the exact device, authenticates on the current Master device and signs its lease. Explain that routine peer traffic uses the shared cloud API key and does not provide per-device attribution. Following `OLD_TOPOLOGY`, a device may obtain the current signed topology from a peer for one hour only if the shared key is unchanged; otherwise it must refresh directly from the Master. If an expired lease prevents that required Master refresh, the device gets a 72-hour grace period, retries hourly using a refresh-only request, and warns the user when its local UI is accessed. If recovery does not succeed by the deadline, it self-detaches and removes its Merka-managed local cloud data before it can rejoin; lease expiry alone does not stop peer RPC under an accepted topology. Warn during enrollment if the device must store its SQLite encryption key in plaintext because no suitable OS secure storage is available. Cancellation, expired sessions, failed authentication or failed delivery must not be presented as successful enrollment.
4. The Master issues the device lease and signs an updated topology version containing the active shared peer API key, then distributes it to the new device and other devices with valid leases. Show **Lease and topology issued, delivery pending** separately from the desktop's confirmed receipt. Only show **Enrolled** when the desktop has acknowledged its credentials; report topology propagation separately because delivery is not atomic. If connectivity is lost, allow retry without inventing a new approval or silently changing the requested capabilities.

### Approve an OS-profile association

1. List pending association requests without treating a notification or receipt as approval. Show the requesting desktop and OS-user identifier.
2. Verify the device lease and revocation status. Show the exact OS-user-to-Merka-profile association being requested; do not present roles, permissions, or per-profile scopes.
3. The Owner selects the intended existing Merka profile, confirms, and authenticates on the Master device. Sign the association record and show **Signed; sync pending** until delivery is confirmed.
4. Reject duplicate or stale associations with a clear reason. A changed or removed association requires a fresh Master approval; it does not change device membership or cloud-level access.

### Revoke and follow up

1. Explain that removal updates the signed topology and rotates the shared peer API key. Peers that have received the newer topology reject the old one; devices partitioned on the old topology may continue communicating until they receive the update or self-detach under the stale-topology recovery rule. Lease expiry alone does not stop peer communication, and revocation cannot recall data already obtained. Authenticate and confirm before signing.
2. Show separate states for signed revocation, propagation/acknowledgements where known, and Tailnet removal. Do not wait for Tailnet removal to revoke Merka access.
3. Keep the Tailnet action outstanding until an authorized reliable source verifies removal or restriction. An offline device or failed lookup is **unknown**, never proof of removal.

### Offline and interrupted operation

Keep last verified state visibly timestamped and distinguish offline, expired, pending verification and rejected. Do not claim global synchronization from a single peer's acknowledgement. An `OLD_TOPOLOGY` response may be resolved through the one-hour peer refresh only when the shared key is unchanged; otherwise it requires direct Master refresh and does not itself authorize erasing data. If the lease has expired and the Master is unavailable, the device starts a 72-hour grace period, retries the narrowly scoped refresh/reissue request hourly, and shows the remaining time when its local UI is accessed. Successful recovery cancels the countdown; otherwise the device self-detaches at the deadline. Temporary Master unavailability while the lease is valid does not trigger self-detach. Authority approval and lease renewal occur during available app sessions; no silent signing or push delivery is assumed. An interrupted or expired pairing starts a fresh verified session rather than reusing stale identity evidence.

## Accessibility and platform behavior

Use native safe areas, keyboard avoidance and platform screen-reader semantics. Provide meaningful labels, focus order and announced state changes; controls must be reachable without color, gestures or camera alone where a secure equivalent exists. Aim for at least 44 by 44 logical points for touch targets where feasible, and validate equivalent native accessibility principles, including 4.5:1 normal-text contrast and 3:1 necessary non-text contrast. Support scalable text, reflow, localization including right-to-left layouts, light and dark system preferences, and reduced motion; avoid clipping or hiding security details at large text sizes. Keep destructive and approval controls clearly named and separately confirmed. Validate these behaviors on both platforms with assistive technology and real devices; this proposal does not assert conformance.

## Dependencies and unresolved decisions

1. Define and validate iOS/Android authority signing and custody, including supported algorithms, authentication, backup, handover and the interaction with the adopted Ed25519 lease format.
2. Design a usable recovery-device enrollment and quorum bootstrap, including what happens if recovery is not configured or all recovery devices are lost.
3. Specify authenticated pairing transport, session expiry, authorized Tailnet identity lookup, acknowledgements and retry/idempotency behavior.
4. Define versioned topology, lease, profile-association and agent request/response contracts, request validation and trustworthy attribution/partial-result signals.
5. Decide whether and how the mobile client receives cloud state and targets an agent under mobile OS networking and lifecycle constraints; do not assume it runs the desktop three-process topology.
6. Define directory publication and first-contact verification, local data retention, profile switching and notification privacy before introducing those capabilities. Specify registration status and retry behavior without making directory availability a prerequisite for local cloud operation.
7. Verify distribution and licensing of the selected dependencies and establish an entirely self-hostable MVP path; distinguish mandatory third-party network access from optional services.
8. Device status follows the [device status tracking design](device-status-tracking.md): each node updates its Yjs presence timestamp every 50–70 seconds, with a three-minute freshness threshold. The mobile and desktop dashboards distinguish replicated last-seen state from the local node's mesh reachability and from individual service readiness. A partition may make an active remote node appear offline, and a fresh timestamp does not guarantee current reachability. This uses the existing topology and Tailnet protections without per-heartbeat signing or a separate sequence counter.
