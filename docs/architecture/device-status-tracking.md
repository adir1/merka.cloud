# Device status tracking

- **Status:** Proposed architecture design; implementation and UI wording remain open.
- **Scope:** Replicated device presence, local mesh reachability, and service availability indicators.
- **Related:** [Security architecture](security.md), [mobile app design](mobile-app-design.md), [desktop-first setup](desktop-first-setup.md).

## Goals

- Show whether a device has been active recently in the Merka cloud.
- Make stale or unreachable devices visible because they affect cloud-wide search and service availability.
- Keep presence lightweight and synchronized through the existing Yjs data plane.
- Do not add a per-heartbeat signing protocol, device challenge, or user credential prompt.

## Replicated presence

Each running `agent-core` periodically updates a small presence object for its own device ID in the Yjs document. The object contains the latest UTC timestamp at which that node published presence. Devices publish approximately once per minute, with a randomized interval of 50–70 seconds, and publish promptly at startup and after reconnecting to the mesh.

Each node writes its own entry; independent device entries avoid ordinary write collisions. Yjs handles synchronization and CRDT convergence. No separate per-device sequence counter is added. A freshness threshold of three minutes is the initial design choice: a timestamp within the threshold is considered online in that replica's current view; an older or missing timestamp is considered offline. The dashboard should show the last-seen time alongside the status.

Presence uses the existing peer data-plane protections: the Master-signed topology and Tailnet. It does not add a device signature for each update. This follows the adopted tradeoff that routine peer traffic does not provide verified per-device attribution. A replicated device ID and timestamp are therefore operational status, not proof of which device authored an update.

## Local connectivity and node status

Replicated presence is a cloud-wide last-known view, not a direct reachability test. Each node also evaluates its own ability to reach the other enrolled nodes in its current topology. If it cannot reach any of those peers, its local dashboard must indicate that this device is isolated from the mesh, even if its locally stored heartbeat timestamp is fresh. This local observation is perspective-specific and must not be written as a globally authoritative peer status.

A dashboard on another node derives a device's status from the latest presence timestamp that has reached its Yjs replica. A partition can prevent fresh timestamps from arriving, so the remote view may show a device offline while that device is still running. Conversely, an active heartbeat is not proof that the device is reachable now.

Device presence also does not prove that every service on that node is ready. `agent-core` presence and the readiness of services such as memory indexing or inference are separate signals. Search and other multi-node operations should report which nodes or capabilities were reachable and whether results are partial; they must not infer complete availability from a fresh device timestamp.

## Audit and sensitive state

Security-sensitive state such as device membership and Master-approved OS-profile associations should use append-only change records where appropriate, with current views derived from those records. This makes unexpected or conflicting changes inspectable and helps identify possible data poisoning. There are no cloud-side profile roles or permission records. Presence itself is a lightweight mutable latest-timestamp record rather than a history of every heartbeat.

An audit record can preserve the claimed device/profile context, received time, and change details, but the shared peer credential does not cryptographically identify the originating device. Where available, record the transport-observed ingress origin (for example, the directly connected Tailnet node) alongside security-sensitive Yjs changes. This may help correlate suspicious writes, but it is only an investigative clue: relays can obscure the original sender, and an authorized data-plane participant can still claim another device ID or write another device's presence entry. Append-only logging improves observability; it does not provide non-repudiation or prevent malicious writes. Cloud-wide access follows signed topology membership; local filesystem access follows OS permissions.

## Initial behavior

- Publish presence while the node's `agent-core` is running and participating in the local Merka cloud.
- Use a 50–70 second randomized heartbeat interval and a three-minute online freshness threshold.
- Display the timestamp and status; show local mesh isolation separately from replicated last-seen status.
- Show service readiness separately from device presence, and mark cloud-wide search results as partial when nodes or required capabilities are unavailable.
- Preserve inspectable logs for security-sensitive changes without treating claimed device IDs as verified authorship.

Exact field names, timestamp encoding, Yjs document placement, retention of diagnostic logs, and user-facing status wording remain to be specified with the implementation and UI designs.
