# Agent-core REST API design

- **Status:** Initial design proposal; not an implementation contract or OpenAPI specification.
- **Scope:** The main HTTP/REST interface owned by `agent-core`, used by the Merka Desktop workspace and browser UI and, where explicitly authorized, other Merka clients.
- **API path decision:** All agent-core REST paths are unversioned; see [ADR 0003](../decisions/0003-unversioned-agent-core-api.md).
- **Related designs:** [Security architecture](security.md), [desktop-first setup](desktop-first-setup.md), [file layout](file-layout.md), [device status tracking](device-status-tracking.md), and [mobile app design](mobile-app-design.md).

## 1. Purpose and ownership

`agent-core` is the source of truth and policy enforcement point for a node's Merka cloud configuration. Desktop, browser, and mobile interfaces present the user experience and submit requests; they must not independently create cloud identity, sign authority records, persist competing cloud configuration, or decide that a cloud operation succeeded.

The service owns the domain workflows and durable state transitions for:

- Creating a cloud and its initial authority/node state, once the genesis and recovery design is finalized.
- Joining an existing cloud through a verified invitation and pairing flow.
- Maintaining local cloud configuration and the signed topology, verifying authority signatures and revisions before applying changes.
- Managing optional public directory registration as state separate from local cloud creation and mesh health. An unregistered cloud remains operational; only an authorized authority can sign and publish its record.
- Coordinating enrollment, device lease, profile-association, and authority workflows under the security architecture.
- Reporting agent, node, and managed-service readiness without confusing process health, cloud membership, and mesh reachability.

The Desktop Bootstrap shell has a distinct role before `agent-core` is installed or available: installation, repair, update consent, and native process lifecycle use narrow platform operations. Once the service is running, cloud configuration belongs to `agent-core` through this API, not duplicated in the shell.

This boundary does not change process ownership: `agent-core` runs on TCP port `13338`; it supervises the local `inference-service` on `13339` and the `memory-service` child over per-user IPC. The inference endpoint is not part of the public agent-core REST contract, and memory-service is not a separately addressed REST service in the intended design. The memory service's current temporary health listener is transitional.

## 2. Existing API surface

There is **not yet an OpenAPI specification for the main `agent-core` REST API**. The `docs/api/` directory is reserved for a future machine-readable contract after this design is reviewed.

The current `agent-core` implementation in `modules/agent-core/src/index.ts` binds to `127.0.0.1:13338` by default and implements only:

| Method | Path | Current behavior |
| --- | --- | --- |
| `GET` | `/health` | Returns the shared service health shape from `@merka/core`. |
| Any other route | — | Returns `404` with `NOT_FOUND`. |

No cloud configuration, pairing, session, search, indexing, agent conversation, or remote peer REST operation is implemented yet. Existing types in `modules/core/src/index.ts` are preliminary shared types, not an API contract.

## 3. Consumers and trust boundaries

The same domain operations may be presented by several clients, but each transport has a distinct caller identity and authorization rule:

| Consumer | Intended use | Required boundary |
| --- | --- | --- |
| Service-delivered browser/WebView workspace | Local user interaction with the running agent | Establish a short-lived workspace session through the approved local bootstrap flow. Enforce permitted origins, CSRF defenses, and session expiry. A reachable loopback port or browser navigation alone is not authentication. |
| Merka Desktop native shell | Bootstrap/lifecycle work and opening the workspace | Use narrow OS-protected IPC for native lifecycle and session establishment; do not expose deployment keys, device keys, or authority keys to renderer code. Domain operations after session establishment go through the service API. |
| Authorized Merka device or mobile client | Cloud operations and remote workspace access when supported | Establish a separate remote user/device context. Master-bound requests use device-key proof and a valid Device Lease; routine peer RPC uses the shared API key and topology version and does not provide per-device attribution. Neither a local browser session nor Tailnet reachability is transferable authorization. |

The API must not combine these credentials into a universal bearer token or accept one trust context as a substitute for another. Exact per-route authentication, transport, and authorization requirements must be recorded before those routes are implemented.

### Network exposure

The stable node port is `13338`; dynamic port discovery is deferred. The current service binds loopback by default. A future configuration that exposes peer operations to authorized Tailnet devices must not also expose browser-session routes or unauthenticated administration to arbitrary network interfaces. Loopback is a routing choice, not caller authentication. Interface binding, local browser origin, service identity, Tailnet ingress, and per-route authorization remain design inputs.

## 4. Proposed HTTP conventions

These are recommended defaults for a future contract; they become normative only when reviewed and captured in the OpenAPI document.

- Keep `GET /health` as a small, unversioned process-health probe for local supervision. It must not reveal cloud secrets or imply cloud readiness.
- Use the unversioned `/api` namespace for domain resources. Do not add version segments to any current or future agent-core API path. API compatibility is handled through the existing protocol, signed-topology, and service-compatibility mechanisms, not URI versioning; see [ADR 0003](../decisions/0003-unversioned-agent-core-api.md).
- Use JSON request and response bodies with explicit schemas, reject unknown or invalid fields where practical, and use UTC RFC 3339 timestamps. Do not put credentials, signed topology, or private-key material in URLs.
- Use resource-oriented paths and standard methods/status codes. Mutations of cloud or authority state must be explicit, authenticated, validated by the service, and auditable.
- Reuse the preliminary `ApiErrorResponse` shape in `@merka/core` as a starting point: `{ "error": { "code": "...", "message": "...", "requestId": "..." } }`. Finalize a stable error-code registry and redaction rules before publishing the spec.
- Add a request/trace identifier to responses and safe diagnostic logs. Never log secrets, session credentials, the shared peer key, leases, private signing keys, or unredacted user file contents.
- Use optimistic concurrency for updates to mutable local settings and authority-controlled state. A stale revision must be rejected rather than silently overwriting a newer signed state; whether to use `ETag`/`If-Match` or explicit revision fields is open.
- Make retried mutations safe. Define idempotency behavior for cloud creation, pairing/enrollment requests, authority operations, and directory publication before exposing retryable endpoints.
- Represent long-running workflows, such as genesis, verified join, and index preparation, as explicit operation resources if they cannot finish within a request. A `202 Accepted` response should identify the operation and its current status; do not report success until the owning service has completed and persisted the transition. Define cancellation and resume semantics per operation.

## 5. Initial cloud and device resources

The following defines the initial resource model to guide API refinement. The `/api` namespace is unversioned by architectural decision. The proposed operations are not yet an OpenAPI contract.

### 5.1. Cloud resource

`GET /api/cloud` reads this agent's current cloud context. The endpoint returns `200 OK` with a JSON representation even when the local device has not created or joined a cloud. That is a valid setup state, not an HTTP error. A service failure or unreadable local state is different and must return an explicit error; it must not be disguised as an unconfigured cloud.

When no cloud is configured:

```json
{
  "state": "not_configured",
  "reason": "not_created",
  "observedAt": "2026-12-15T04:30:00Z",
  "cloud": null
}
```

`reason` is one of `not_created`, `not_joined`, `setup_not_selected`, or `unknown`. Report a specific reason only when local state supports it; otherwise use `unknown`. A pending create/join transaction should be represented by its operation state and not misreported as a completed cloud.

When configured, return a summary rather than the full signed topology or credentials:

```json
{
  "state": "configured",
  "reason": null,
  "observedAt": "2026-12-15T04:30:00Z",
  "cloud": {
    "id": "urn:merka:cloud:example",
    "createdAt": "2026-12-14T20:00:00Z",
    "membership": "authority",
    "directoryRegistration": "not_registered",
    "health": {
      "overall": "degraded",
      "security": { "status": "healthy", "checkedAt": "2026-12-15T04:29:58Z" },
      "tailnet": { "status": "connected", "observedAt": "2026-12-15T04:29:58Z" },
      "presence": {
        "mostRecentHeartbeatAt": "2026-12-15T04:29:40Z",
        "freshness": "fresh",
        "observedAt": "2026-12-15T04:29:58Z"
      }
    }
  }
}
```

These are proposed fields and enum values. `createdAt` must come from the cloud's verified genesis record; if genesis does not yet include a signed creation timestamp, that record must be updated before the API can claim the value is authoritative. `membership` describes this node's role, not a person-level permission. `directoryRegistration` is separate from cloud membership and may be `registered`, `not_registered`, `pending`, or `unknown`.

The health summary is a perspective-specific snapshot, not one proof that the whole cloud is healthy:

- `security` summarizes local verification, such as whether the active authority signature/topology is valid and whether this device's lease is known valid. It must not equate missing or stale evidence with `healthy`.
- `tailnet` reports this node's locally observed Tailnet connectivity. It does not imply that every peer is reachable.
- `presence` reports the latest replicated Yjs device-presence timestamp known to this node. Per the [device status design](device-status-tracking.md), this is last-known operational data, not a signed heartbeat or verified device attribution. Freshness uses the three-minute initial threshold; the payload includes observation time so clients can recognize stale snapshots.
- `overall` is a derived display summary. Component status and observation time remain available so a client does not infer a cause from the aggregate label.

Unknown or unavailable component data must use `unknown` or `null`, never a healthy-looking default. The API should distinguish a configured cloud with degraded security or connectivity from a cloud that has not been configured.

Proposed cloud operations:

| Method and path | Meaning | Important constraints |
| --- | --- | --- |
| `GET /api/cloud` | Read current cloud setup and summary state. | `200` with `state: not_configured` when there is no cloud; never return secrets or the full topology in this summary. |
| `POST /api/cloud` | Start a new cloud locally. | `agent-core` generates/owns cloud identity and persists genesis; client-supplied IDs or authority credentials are not trusted. Return an operation for a long-running setup. |
| `PUT /api/cloud` | Replace the explicitly client-editable cloud settings. | Mutable fields are not finalized. Do not allow this method to overwrite `cloudId`, `createdAt`, membership, signed topology, peer key, leases, security findings, Tailnet state, or heartbeat data. Require a revision/conditional update. |
| `DELETE /api/cloud` | Detach this local agent from the current cloud and remove the applicable Merka-managed local cloud state according to the retention policy. | This does not destroy the distributed cloud, revoke other devices, or delete original user files. If this node is the authority, refuse until safe authority handover/retirement is defined and completed. |

Joining an existing cloud is a device-enrollment operation, not a `PUT` that replaces a cloud object. Optional directory registration is likewise a distinct authority operation and does not change this resource's identity.

### 5.2. Device resources

Use `GET /api/device` for the **current local device**, including before it has joined a cloud. Its response should make local identity and membership state explicit, for example `not_joined`, `joining`, or `joined`; include the device ID only once locally initialized. `POST /api/device/join` starts or resumes this device's verified join transaction and returns an operation/status resource when pairing is asynchronous.

`GET /api/devices` returns the other devices known in the configured cloud's verified topology, with each record's last-known presence and locally observed reachability/readiness kept distinct. `GET /api/devices/{deviceId}` returns one such device or `404`. With no configured cloud, the collection returns `200` with `state: not_configured` and an empty `devices` array, rather than suggesting that an empty cloud roster was successfully synchronized.

Candidate device summary fields are `id`, `nodeName` when present in verified topology, `leaseStatus` (not the lease credential), `tailnetReachability`, `lastHeartbeatAt`, `presenceFreshness`, separate managed-service readiness, and `observedAt`. Do not expose device private keys, signed lease contents, the shared peer API key, or unverified attribution. Reachability and heartbeat freshness are local observations; a peer can be active while this node sees it as unreachable or stale.

Proposed device operations:

| Method and path | Meaning | Important constraints |
| --- | --- | --- |
| `GET /api/device` | Read this node's local identity and cloud-membership state. | Works before enrollment; local browser access still requires the approved workspace bootstrap/session flow. |
| `POST /api/device/join` | Start or resume joining this device to an existing cloud. | Requires a verified invitation, device-key proof, and exact Tailnet identity verification in the same live pairing session. A cloud ID or directory record alone is insufficient. |
| `PUT /api/device` | Replace the explicitly mutable metadata for this device, provisionally its displayed node name. | The writable fields and authority workflow are not finalized. Any value covered by a lease or signed topology must be approved and re-signed by the authority; the caller cannot overwrite membership or health state. |
| `GET /api/devices` | List other devices from the verified topology and local observations. | This is a last-known view; include freshness/observation metadata and report unknown rather than infer global reachability. |
| `GET /api/devices/{deviceId}` | Read one known peer device. | `404` for an unknown peer; never return its credentials. |
| `DELETE /api/devices/{deviceId}` | Revoke a peer device from the cloud. | Authority-only. Complete by signing and persisting a new topology and rotating the shared peer API key; report propagation separately. This does not remove the device from Tailnet or recall data it already obtained. |

The distinction between local detachment (`DELETE /api/cloud`) and authority revocation (`DELETE /api/devices/{deviceId}`) is intentional. Local removal does not claim that every peer has applied a revocation. Exact local retention, authority shutdown, and retry/idempotency behavior must be specified before implementation.

## 6. Cloud configuration workflow requirements

The first UI-facing cloud configuration contract should make the service own these transitions:

1. **Start New:** The client requests genesis with the user's choices; `agent-core` performs the locally authorized authority-key and cloud-state workflow, derives the genesis `cloudId`, initializes the first node, and persists state. Key custody, initial node authorization, and recovery readiness are still unresolved; the API must not claim creation is complete until their required contracts exist and have succeeded.
2. **Optional registration:** The create request may skip directory publication. If requested, `agent-core` first persists the local cloud and then submits only the authority-signed public directory record. It records local cloud state separately from registration state, keeps the cloud when publication fails, and supports a later authorized registration request without rotating the genesis ID.
3. **Join Existing:** `POST /api/device/join` starts a verified pairing transaction; the service binds the invitation, device-key proof, and Tailnet identity evidence into the same live session. It applies the returned lease and signed topology only after verification. A directory lookup alone never enrolls a device.
4. **Report state:** The API returns service-observed state and freshness. A cached or replicated view must be identified as such and cannot replace signature verification or authority approval.

The client sends intent and displays outcomes; it does not write the authoritative cloud record or claim success based only on a successful HTTP response before durable service completion.

## 7. Errors and state outcomes

The future contract should define consistent HTTP status and error-code mapping. At minimum, distinguish:

- Malformed or schema-invalid request.
- Missing or expired local/remote session.
- Authenticated caller lacking the required authority or operation permission.
- Missing cloud/device/operation resource.
- Conflict with existing state, duplicate operation, or stale topology/revision.
- Required pairing or Tailnet evidence unavailable or mismatched.
- Portal unavailable or directory registration rejected, while local cloud state remains available.
- Managed service unavailable, operation still pending, or partial mesh/search result.

An error response must state what failed and the safe next action without leaking secrets or implying a transition that did not occur. For asynchronous work, expose failure in the operation resource and keep it distinct from transport-level errors. A network timeout after a mutation is an uncertain outcome: the client must query the operation or retry with the same idempotency key rather than create a second authority or enrollment transaction.

## 8. Open design decisions before generating OpenAPI

1. Define protocol and service compatibility behavior for the unversioned routes; do not add version segments to paths.
2. Decide whether `/api/cloud` represents the single active cloud context or needs an explicit cloud selector to support multiple simultaneous cloud memberships.
3. Finalize the cloud response schema, including the signed source of `createdAt`, membership state, health component enums, and which mutable metadata `PUT` may change.
4. Specify how the service origin is shared by the Desktop WebView and standalone browser, including secure workspace-session bootstrap, allowed hosts/origins, CSRF protection, cookie/session lifetime, and remote browser access.
5. Define route-by-route auth: local workspace session, Tauri/native IPC, peer shared-key/topology validation, or Master-bound device key and lease. Specify interfaces on which each route can be reached.
6. Finalize genesis, initial authority custody, first-node authorization, and recovery readiness before publishing cloud-creation schemas.
7. Define signed invitation and pairing-session payloads, verification evidence, expiration, retry/idempotency, and credential-delivery acknowledgement.
8. Specify local registration-state persistence and mapping to the portal directory API, including uncertain timeout recovery.
9. Define safe local cloud deletion/retention and authority shutdown or handover; do not imply global cloud deletion.
10. Define the asynchronous operation lifecycle, durable retention, progress/error shape, cancellation policy, and whether server-sent events or WebSockets complement polling.
11. Define stable error codes, HTTP status mapping, request IDs, revision/concurrency format, pagination, body limits, and rate limits.
12. Complete the separate file-indexing/search design and the agent conversation/session design before freezing those resource groups.
13. Decide which endpoints are local-only versus available to authorized Tailnet peers and how the fixed-port server prevents cross-origin browser access from becoming a local-network capability.
14. Choose the OpenAPI version, schema conventions, and validation/generation tooling. The generated artifact should be added at `docs/api/agent-core.openapi.yaml` only after this design is reviewed; it must describe actual agreed contracts rather than turn candidate examples into implementation claims.

## 9. Contract ownership and change discipline

The OpenAPI document will be the machine-readable HTTP contract; this architecture design records why the boundaries and invariants exist. Shared request/response types may live in `@merka/core`, but they do not replace OpenAPI documentation or runtime validation. For each endpoint, keep its OpenAPI schema, shared type, server validation, and client usage aligned. Changes to cloud identity, authority, enrollment, or authentication semantics require security-architecture review before the API version is changed or deployed.
