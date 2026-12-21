# ADR 0003: Unversioned agent-core API paths

- **Status:** Accepted
- **Date:** 2026-12-14

## Context

The proposed agent-core REST interface needs stable paths for the Desktop workspace, browser, and authorized Merka clients. An initial API design draft proposed URI version segments, but the cloud already has protocol and topology compatibility mechanisms. Embedding a second, independent version sequence in every API path would duplicate that compatibility model and is not desired.

## Decision

1. **Do not version agent-core API paths.** Current and future endpoints must not include URI version segments. Use the stable `/api` namespace for domain resources (for example, `/api/cloud` and `/api/devices`); keep the existing process-health probe at `/health`.
2. **Use the existing compatibility mechanisms.** API compatibility is implicit in the shared service/protocol compatibility and signed cloud-topology mechanisms discussed in the architecture. This ADR does not create a separate REST version number or redefine those mechanisms.
3. **Coordinate incompatible changes.** Before changing an API contract incompatibly, define and validate the applicable service/protocol compatibility behavior and rollout requirements. Do not solve incompatibility by adding a versioned path.
4. **Apply this to the whole API.** The rule covers all agent-core endpoints, not only the initial cloud and device resources. The generated OpenAPI document must use the same unversioned paths.

## Consequences

- Endpoint paths remain stable as protocol and cloud state evolve; clients cannot select an API generation by changing the URL.
- API changes need explicit compatibility and rollout review. The exact negotiation behavior for each contract and the interaction between service compatibility and signed topology still need to be specified.
- The API design and its future OpenAPI document must not introduce `/vN` route prefixes.

## References

- [Agent-core REST API design](../architecture/agent-core-rest-api.md)
- [Shared protocol types](../../modules/core/src/index.ts)
- [Security architecture](../architecture/security.md)
