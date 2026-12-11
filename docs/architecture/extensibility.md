# Merka.cloud Extensibility and Services

- **Status:** Vision and initial policy direction; plugin runtime, marketplace, service catalog schema, and deployment protocol are not implemented.
- **Scope:** Cloud-coordinated services, capability discovery and routing, local extensions, and a future Merka.cloud marketplace.
- **Related:** [Platform overview](platform-overview.md) §6, [security architecture](security.md), [device status tracking](device-status-tracking.md), [local model management](local-model-management.md), [file layout](file-layout.md), and [desktop-first setup](desktop-first-setup.md).

## Vision

Merka.cloud should let a node offer services that fit its hardware, data, and role, while other enrolled nodes discover and use those services when needed. `agent-core` coordinates this through a cloud-wide registry of service instances and capabilities replicated with Yjs. A capable node could offer a local LLM API; another node could provide home-video streaming, audiobooks, or organization software. The service may be available on one node or several, and the cloud can continue operating with partial availability.

Users should also be able to discover and add services and extensions from a Merka.cloud marketplace. A service may be a complete self-hosted application, rather than only a tool callable by an agent. Extensions may instead add a skill, a narrow tool, a provider integration, or a small isolated executable. These are related forms of extensibility, but should not be forced into one execution model.

The intent is to coordinate availability and routing cloud-wide, not to make every service execute on every node. Hardware, OS support, local data, user choice, and service-specific requirements determine where a service can run.

The expected experience is an Owner-reviewed recommendation, followed by automatic operation: `agent-core` discovers node capabilities and recommends suitable service placements in the Dashboard. The Owner accepts the capability or service origin and the proposed placement scope once. The cloud then installs the latest compatible release and automatically keeps it current without asking for approval on each version.

## Existing provider sketch in platform-overview.md §6.2

The existing design treats Merka as a capability-oriented system:

- A **provider manifest** describes the capabilities implemented by a local plugin, with Container, Binary, and WASM given as possible provider forms. The example is a Postgres container that can provide `sql.store.v1` and `vector.store.v1`.
- A **registrar**, described as part of Process 1, scans `/etc/merka/providers/` and registers local implementations into a dependency graph.
- Section 6.3 resolves requested capabilities against installed providers, applies a preferred-provider setting or heuristic, and binds a selected provider's connection information to its dependent agent.

This is a useful starting point for local capability discovery and late binding. It does not yet define cloud-wide service inventory, marketplace delivery, service lifecycle or data ownership, inter-node routing, nor how the root-level `/etc/merka` paths fit the current per-OS-user service-home design. The present platform overview also predates the fixed baseline of `agent-core`, `inference-service`, and `memory-service`; the relationship between that baseline and arbitrary additional services needs an explicit decision.

## Separate the concepts

Use precise terms so that packaging, execution, and routing policy do not become one overloaded "plugin" concept:

| Concept | Meaning |
| --- | --- |
| **Capability** | A versioned contract an agent or service can request, such as `llm.chat.v1`, `media.stream.v1`, or `vector.search.v1`. It describes an interface and behavior, not a particular executable. |
| **Service** | A long-running or independently managed application/API that provides one or more capabilities on a node. It may keep node-local data and may be usable by people as well as agents. |
| **Extension** | A smaller customization of an existing Merka process or workflow: for example instructions/skills, a provider adapter, or a constrained tool executable. It need not be a long-running network service. |
| **Package** | A distribution unit that can contain a service, extension resources, or both. Its contents and declared requirements are metadata until installed and explicitly enabled. |
| **Service instance** | One running or desired instance of a service on a particular node, with its own health, capabilities, and node-local configuration. |

One product may contain multiple packages or services. For example, an LLM package could include a provider adapter and an optional inference service. The adapter implements Merka's provider contract; the service hosts the model. The registry should describe both without making their lifecycles indistinguishable.

## Ecosystem patterns to borrow

- **OpenClaw:** Discover packages from manifests, register typed capabilities centrally, and let host surfaces consume the registry. Keep package installation/enablement separate from whether a declared tool or capability is exposed for use.
- **Pi:** Keep the core agent loop small and offer explicit extension APIs for tools, commands, providers, and lifecycle events. Packages can group executable extensions with non-executable resources such as skills and prompts. Treat in-process extensions as trusted code with the host process's privileges, not as isolated plugins.
- **GitHub Copilot:** Compose skills, hooks, agents, MCP configurations, and UI extensions in one installable package, while allowing client-specific components. Reuse portable formats such as Agent Skills and MCP when they match the need, but do not assume every client supports every component identically.

For Merka, these patterns suggest separating **package discovery**, **local enablement**, **capability registration**, **cloud-wide service advertisement**, and **routing** into explicit stages. A portable skill or MCP server may be useful at the extension layer, but neither replaces Merka's service identity, node lifecycle, capability compatibility, data-boundary, or cloud registry contracts.

## Candidate registry model

Think of the cloud-wide catalog as three related views rather than one replicated installation record:

1. **Service definitions:** Stable service identity, publisher and origin, latest release metadata and artifact digest, supported platforms, declared capabilities and interface versions, resource requirements, dependencies, logical persistent data sets and their local storage mapping requirements, and lifecycle/health contract. A definition should identify which service-owned data Merka can include in its backup scheduling without publishing the node's actual paths.
2. **Cloud intent:** The capability or service origin accepted by the Owner, the approved placement scope or eligibility rule, whether it is enabled, and an always-track-latest update policy for the full approved component/dependency set. The version policy is `latest`, not an Owner-selected pin. This is a standing authorization for compatible future releases from the accepted origin, not merely a record of what is installed.
3. **Node instance advertisements:** A node's service-instance ID, currently installed release and artifact digest, offered capabilities, compatibility, observed lifecycle state, last health update, and opaque routing identity tied to the enrolled node. Actual endpoints, local paths, private settings, credentials, and service data stay local.

The first two views answer "what is this cloud using or asking for?" The last answers "where is a compatible instance available now?" Keep desired state separate from observed state: a replica may contain an install request while the service is absent, still starting, unhealthy, or unreachable.

Yjs can distribute versioned metadata and converge these views, but it does not install software, grant permission, prove a service is safe, or ensure a remote node is currently reachable. Presence and readiness are observations with timestamps and can be stale during partitions. Routing must handle unavailable instances, report degraded/partial operation where relevant, and avoid treating a stale advertisement as a successful connection.

### Candidate service-instance fields

Names and serialization are deliberately open. An initial service-instance record may need:

| Field | Purpose |
| --- | --- |
| `serviceId`, `instanceId`, `nodeId` | Stable service identity, instance identity, and hosting enrolled node. |
| `release`, `manifestDigest`, `publisherId` | Bind the installed instance to the verified package metadata and release currently running. |
| `capabilities[]` | Capability IDs, interface versions, and relevant non-sensitive feature/quality metadata. |
| `state`, `health`, `observedAt` | Desired/starting/ready/unavailable/failed status and its freshness. |
| `routeRef` | A logical reference resolved by `agent-core` through the enrolled node and Tailnet, not an arbitrary untrusted URL. |
| `requirements` or `constraints` | Only the coarse, non-sensitive data needed to select the service, such as supported model/context size or media format. |
| `dataDeclarationRef` | Reference the service definition's declared persistent datasets and backup requirements; do not publish local paths or data contents. |

Treat this as a discussion aid, not a finalized schema. Keep high-frequency heartbeats and bulky diagnostics out of the service-definition records; use the existing device-presence design as a separate availability signal where possible.

## Candidate lifecycle and coordination

An eventual flow separates recommendation and initial trust approval from autonomous deployment and updates:

1. Nodes discover their hardware and supported runtimes. `agent-core` shares only the coarse capabilities needed for planning, subject to a defined privacy boundary.
2. `agent-core` compares those capabilities with marketplace service definitions and presents Dashboard recommendations: which service or capability fits which node, why it fits, required resources, and what data/network access it declares. A recommendation has no installation side effect.
3. The Owner accepts the capability or service origin and the proposed placement scope once. This approval becomes durable cloud intent, authorizing automatic installation and updates of the latest compatible releases from that origin on the approved or eligible nodes. The Owner is not asked to approve each version.
4. A targeted node observes the authorized intent, resolves the latest release and its dependency set from approved origins, checks compatibility and local execution limits, then downloads to staging and verifies signatures and hashes before activation. Do not execute package code during discovery or review.
5. The local service manager configures and starts the service with its allowed local data paths and secrets. `agent-core` publishes observed version, status, health, and capabilities to the cloud registry.
6. `agent-core` routes capability requests to currently compatible, ready instances and reports failures or partial availability. As new compatible releases appear from approved origins, the cloud stages, verifies, updates, health-checks, and advertises them automatically. Preserve a recovery path to the last known working release when an update fails.
7. Service definitions declare their persistent data sets and local storage mapping requirements so Merka can include them in its own backup scheduling. Merka can determine the cadence and coordinate backups; service removal and data deletion remain separate operations.

Cloud intent should cover a service's authorized placement scope, not imply that every service must run on every node. Automatic placement and updates operate within the accepted capability/origin and placement scope. If a release introduces a new external origin, incompatible requirements, or access outside the approved service declaration, do not silently broaden the standing approval; how such exceptional changes are surfaced remains to be designed.

## Marketplace boundary

The future `merka.cloud` marketplace is the implicitly trusted default source for signed catalog metadata and immutable package artifacts. An Owner can accept a capability or marketplace origin once; after that, the cloud follows the latest compatible releases and updates automatically without per-release prompts. This trust is for the marketplace's published artifacts and metadata, not arbitrary sources those packages reference.

If a marketplace listing references GitHub or another external origin for code or dependencies, identify that origin clearly and require an additional, scoped trust approval before fetching or executing it. Approval should bind to a meaningful source identity, such as a repository or publisher namespace, rather than granting blanket trust to a hosting site; once approved, it permits the latest compatible versions from that origin. Each downloaded release still needs an immutable content digest and integrity verification. Candidate distribution properties include publisher identity, signed metadata, compatibility declarations, provenance and license information, and a review/update history. A signature establishes origin and integrity, not benign behavior. Marketplace moderation, vulnerability handling, revocation notices, offline use, mirrors/caches, and publisher-key recovery all need their own designs.

Implicit marketplace trust does not remove the initial Owner approval for accepting a capability or service origin, nor does it mean that a published package is harmless. It means that a package published by the trusted marketplace does not need an additional source-trust prompt before its approved capability can be used.

Do not sync executable bytes, credentials, access tokens, private config, local data, or model weights as Yjs state. Sync only the registry/intent metadata that participating nodes need. Large artifacts may be downloaded from the marketplace or a verified cache, then independently checked against signed metadata and digest before activation.

## Security and trust constraints

- A manifest is a declaration, not a sandbox or permission boundary. Runtime enforcement must constrain filesystem access, network access, subprocess creation, secrets, resources, and service-to-service calls.
- The initial Owner approval accepts a capability or source and its deployment scope; the cloud may then install and update the latest compatible version of every approved component without release-by-release prompts or version pins. Local pause/disable, device removal, compatibility rejection, and integrity failure remain separate operational controls.
- Merka marketplace artifacts are implicitly trusted as the default source. External references require additional scoped trust approval. In either case, verify publisher metadata, signatures and digests; source trust is not proof of safe behavior.
- Enrolled cloud devices are implicitly trusted members for cloud operations. A device authorized by cloud intent may install and run services within its local execution boundary; a compromised device can be removed from the cloud using existing device-revocation mechanisms. The existing topology authenticates cloud membership, not an individual service process or package publisher.
- Existing peer traffic deliberately lacks verified device attribution. If Yjs-advertised intent or instance state is mutable by an authorized peer, claimed `nodeId` and service health are not cryptographic proof. The deployment intent must be authenticated as an Owner-authorized action before it can trigger remote installation; the exact signed-record and replay/cancellation behavior remains open.
- Current profile associations select local context but do not grant cloud-side permissions. A service that exposes a node's local files or data to all enrolled devices can widen access substantially. Define data ownership, source selection, and whether a service is cloud-wide before enabling it; do not imply profile-level access control that the security design has rejected.
- Store credentials and secrets only in node-local OS-protected storage where available. Never distribute them through marketplace metadata, Yjs, package manifests, or cloud-wide configuration.
- Declare service-owned persistent datasets and local storage mapping requirements in the service definition so Merka can schedule backups intelligently. Actual paths, backup contents, retention, and restore state remain local or in the selected backup system, not in the Yjs registry.
- Business software may provide its own authentication boundary. Designing or standardizing service-specific user authentication is explicitly outside this proposal.
- Tailnet encrypts transport, but does not solve service authorization, safe routing, malicious or compromised enrolled nodes, package supply-chain risk, or local privilege boundaries.

## Main design challenges to resolve

1. **What is a service?** Define whether the catalog covers only managed HTTP/WebSocket APIs, arbitrary self-hosted applications with UIs, agent-callable tools, scheduled workers, and dependencies—or stages these classes separately.
2. **Where does code run?** Choose among in-process extensions, restricted WASM, standalone executables, containers, or combinations. Set the isolation guarantees and define how they fit the three-Bun-process baseline and per-OS-user service homes.
3. **How is standing approval represented?** Define how an Owner remotely accepts a capability/source and placement scope, how target nodes authenticate that intent, and how revocation, cancellation, partition recovery, local rejection, and device removal interact. Normal version updates should not require repeated approval.
4. **How are services authorized and routed?** Specify capability contracts, endpoint discovery, version negotiation, request authentication, service identity, timeouts, failover, data locality, and privacy disclosure when a request leaves its originating node.
5. **How does the catalog converge?** Decide whether cloud intent is Master-signed, whether nodes can advertise services independently, how conflicting desired versions resolve, and how old or partitioned replicas avoid unintended installation or downgrade.
6. **How is service data managed?** Define declared persistent data locations, database ownership/encryption, Merka-managed backup scheduling, consistency and restore hooks, migrations, retention, uninstall semantics, and services that need shared versus strictly node-local state.
7. **How are dependencies and resource claims handled?** Model dependencies, hardware compatibility, capacity reservations, GPU/model conflicts, storage/network requirements, startup ordering, failure recovery, and user preference without making `agent-core` a fragile global scheduler.
8. **How is marketplace trust earned and maintained?** The marketplace is the implicit default trust source, while external references need additional scoped approval. Design publisher onboarding, signing-key rotation, artifact provenance, review/moderation, vulnerability response, automatic latest-version updates, rollback, and offline verification. Do not equate popularity or a valid signature with safety.
9. **How does the UI explain consequences?** Present the service's publisher, release, node placement, data/network access, requested capabilities, availability, and failure state in understandable terms, without overwhelming users or implying stronger isolation than exists.

## Suggested first milestone

Before marketplace or arbitrary third-party execution, define a small service contract and implement registry behavior for the already planned local inference service:

- Describe `inference-service` as a node-local provider of a versioned LLM API capability.
- Advertise its presence/readiness and supported non-sensitive model/runtime capabilities through the cloud registry.
- Let `agent-core` route a request to a compatible, ready node and handle that node becoming unavailable.
- Keep model download/activation in the existing local model-management flow; do not replicate model weights or credentials.
- Test mixed availability and stale advertisements across disconnected/reconnected nodes.

This would validate service identity, capability versioning, Yjs registry shape, routing, and degraded behavior against a real requirement before expanding to self-hosted media or business applications. It would not by itself settle marketplace, sandboxing, or third-party trust.
