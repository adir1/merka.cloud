# Merka.cloud Security Architecture

- **Status:** Core trust decisions adopted below; wire-format and implementation details remain in progress.
- **Scope:** Cloud creation, mobile or desktop authority custody, leased device credentials, encrypted desktop storage, Master-approved OS-profile associations, device removal and recovery, and Tailnet network boundaries.

This document establishes the security architecture for Merka.cloud. The portal is an optional public cryptographic discovery directory, not an account provider: cloud creation and administration do not require signing in to merka.cloud or registering with its directory. A Merka cloud can operate among its devices while unregistered; registration publishes a public locator record and is not cloud creation, membership, or authorization. Tailnet provides encrypted network transport and peer reachability. Each Merka cloud defines its authority, a signed and versioned topology, member profiles associated with local OS profiles by Master approval, and device leases for Master control-plane requests. Profiles are identity/context associations, not cloud-side roles or permission grants.

---

## 1. Security Principles

- **Intelligent overlay, not file encryptor:** Data files remain in their native locations on their host devices and are governed by native OS filesystem permissions and access control lists. Merka does not replicate or re-encrypt user data files; it operates as an intelligent indexing, metadata, and capability overlay.
- **Cloud authority:** Mobile-first cloud creation and authority custody are recommended, with hardware-backed keys and user authentication where supported and validated. Desktop-first cloud creation and desktop authority custody are also supported, without requiring a phone; their key protection, initial authorization, handover and recovery mechanisms still require design and validation. In either path the cloud authority key is generated locally and is not published to the directory.
- **Optional directory registration:** Registry publication is an explicit, optional discovery choice, separate from creating a Merka cloud. An unregistered cloud can operate across securely paired devices without a public directory record. An authorized authority device may register it later through Merka Desktop or a Merka mobile app; registry unavailability must not undo or block local cloud creation.
- **Two device communication paths:** Routine peer-to-peer RPC uses the active shared cloud API key and topology version from the Master-signed topology. All devices holding that topology can impersonate one another on this path; individual peer attribution is intentionally not provided. Device keypairs and time-limited, authority-signed **Device Leases** authenticate requests to the Master, including topology retrieval and profile-association requests. Neither Tailnet reachability nor the shared peer key grants authority to change the topology or profile associations.
- **Physical-device trust boundary:** Once a device is cryptographically proven to belong to a Merka cloud, Merka trusts that device to operate on behalf of the cloud and allows a person with physical access to prompt the Agent and review information prepared for their authorized local context without a separate Merka login. Physical access does not grant access to another OS account's private context or authorize a remote browser or process merely because it can reach the service.
- **Login-session background operation by default:** The Desktop app starts and owns the active OS user's `agent-core`; it remains running when the app window is hidden in the system tray/menu bar and continues work while that session is locked and the device is awake. Explicitly quitting Desktop or logging out stops the per-user agent and its child services. A user-controlled login item may start Desktop at login. Machine-wide system-service elevation is scheduled post-MVP and is not part of MVP setup; any later service mode requires separate administrative installation and per-user file-consent requirements. Routine peer operation uses the locally verified topology and its active cloud API key. The Master need not be online for routine sync, but topology refresh, lease renewal, and profile-association approval require the authority control plane.
- **Two information scopes:** Cloud-wide data is available on enrolled cloud devices. User-specific data, memory, drafts, and prepared reviews are separated by local OS-user context and must not be exposed to a different OS user. Cloud-wide derived output must not silently copy private local context into shared cloud state.
- **Per-device database encryption:** Each local SQLite database gets a unique key generated on that device during cloud creation or enrollment. Store it separately from the database in secure OS storage or a hardware-backed enclave where available. If no suitable facility is available for unattended service use, store the key in plaintext with restrictive per-user filesystem permissions and an explicit enrollment warning. This accepted fallback does not protect against malware running as that OS user or an OS administrator.
- **External inference credentials:** External model providers are opt-in and configured in Desktop Settings. The API key is handed to `agent-core` over authenticated per-user IPC and stored only in the OS secure credential store; if secure storage is unavailable, external inference remains disabled rather than falling back to a plaintext key file. The key, provider settings, and usage ledger are local to the OS-user service home and must not be replicated through Yjs or included in cloud topology, logs, or ordinary backups.
- **Local-first desktop administration:** Any person with access to an authorized OS account may use its local Merka context without another Merka login. The Master approves the association between that OS-user profile and a Merka profile. The association does not create per-profile roles, capability grants, or cloud-side content permissions.
- **Profile association and trust boundaries:** Yjs documents and local databases are untrusted replicated/cached state. A Master-signed association record confirms which Merka profile is selected for an OS-user context; it is not a permission assertion. The cloud has no additional profile-level authorization layer.
- **Signed topology synchronization:** Yjs carries the Master-signed topology and profile-association records, but is not an authority. Each node verifies the Master signature and association state before applying changes.
- **Simple local profile mapping:** Merka profiles name or contextualize users within the cloud. A Master-approved association maps an OS-user identifier to a Merka profile; this association is not a login credential or role grant.
- **Hybrid identity:** The shared API key identifies possession of current cloud membership for peer RPC, not an individual device. A device key and lease identify and authorize a device on requests to the Master. An OS account and approved cloud-local profile establish the local user context. Platform authentication can support sensitive approvals without making an Apple, Microsoft, or Google account the cloud authority. Tailnet remains the required transport and enrollment-verification mechanism described in sections 3.2 and 3.3.

---

## 2. Identity & Trust Model

```mermaid
flowchart TD
    subgraph AuthorityAnchor["Cloud Authority (mobile recommended, desktop supported)"]
        CA["Cloud Authority Key<br/><i>Platform-specific custody and recovery</i>"]
    end

    subgraph Members["Cloud-Local Member Profiles"]
        MO["Merka Profile A"]
        MP["Merka Profile B"]
        MC["Merka Profile C"]
    end

    subgraph EnrolledDevices["Device Nodes (Worker / Satellite)"]
        D1["Desktop Node (macOS / Windows / Linux)<br/><i>Single Encrypted SQLite DB (Merka-managed)</i><br/><i>Standard local Ed25519 keypair</i>"]
        D2["Secondary Laptop / Node"]
    end

    subgraph Transport["Network Layer (Tailnet)"]
        TN["Tailnet WireGuard Mesh (P2P NAT Traversal & Reachability)"]
    end

    CA -->|"Approves OS-profile association"| MO
    CA -->|"Approves OS-profile association"| MP
    CA -->|"Approves OS-profile association"| MC
    CA -->|"Issues lease + signed topology/key"| D1
    CA -->|"Issues lease + signed topology/key"| D2
    D1 <-->|"Shared API key + topology version"| D2
    D1 -.->|"Encrypted Point-to-Point Transport"| TN
    D2 -.->|"Encrypted Point-to-Point Transport"| TN
    D1 -->|"Selects local context by OS-user association"| MC
    D1 -.->|"Lease-authorized association requests"| CA
```

### 2.1. Trust Hierarchy Summary

| Identity | Security Primitive | Where Stored | Role & Authority |
| --- | --- | --- | --- |
| **Cloud Authority (Anchor)** | Authority signing key; `cloudId` identifies the genesis authority | Held by the current Master device; mobile or desktop custody and recovery mechanisms must be validated per platform | Sole signer of topology and profile-association records; approves device leases; handles recovery and publishes discovery records |
| **Signed topology** | Master-signed, versioned document containing the active shared peer API key and enrolled-device roster | Stored by enrolled services; secret-bearing and distributed only within the cloud | Establishes the current peer-communication epoch. Its signature is not encryption or individual-device authentication |
| **Member Profile** | Cloud-local identity/context record and Master-approved OS-profile association | Association synced across nodes via Yjs CRDT; local context resides in the OS user's Merka home | Identifies the Merka context associated with an OS user; it carries no cloud-side role or permission grants |
| **Local OS account** | OS-authenticated user context and approved profile association | OS account and per-user Merka home; local IPC identifies the OS principal | Selects the associated local Merka context; does not by itself enroll a device or establish cloud authority |
| **Device Node Key** | Locally generated Ed25519 keypair | Held by the service; `clouds/<cloud-id>/node.key` is the planned file layout, with OS protection and secure-storage integration to validate | Signs Master-bound topology and profile-association requests. It does not authenticate ordinary peer RPC |
| **Device Lease** | COSE_Sign1/CWT credential | Stored in local service state protected as described in section 3.1 | Time-limited Master-signed credential binding a device key to the cloud and allowed control-plane request types; the requester must also prove possession of the private key |
| **Tailnet Identity** | Tailscale machine key & user identity | Managed by Tailscale daemon | Network routing, WireGuard transport encryption, and peer reachability |

### 2.2. Cloud creation and optional directory registration

A Merka cloud is a cryptographic trust domain among devices, not a row in the public directory. The authority key and genesis `cloudId` identify the cloud; the Master-signed topology and enrolled devices establish its membership and operation. A cloud may remain **unregistered** indefinitely and still operate among devices enrolled through the cloud's verified pairing/invitation flow. The public directory only helps a party that already knows the `cloudId` look up its public record; it is not required for cloud creation, peer communication, authorization, or device enrollment.

During **Start New**, offer an unchecked-by-default checkbox labeled **Skip optional Merka.cloud directory registration for now**. Explain that selecting it creates a normal working cloud without publishing a discovery record, and that registration can be initiated later from the Desktop dashboard or an authorized Owner's mobile app. The user must be able to complete local creation when offline or when the directory is unavailable; report local cloud state and directory publication state separately.

If registration is not skipped, create the cloud locally first, then submit the signed public directory record when connectivity is available. If submission fails, retain the cloud and show **Not registered** or **Registration pending** accurately; do not report the cloud creation itself as failed or the cloud as discoverable. Later registration is an explicit authority action: the app generates/signs the public record with the existing cloud authority key and submits it to the directory. It must not rotate the genesis `cloudId`, publish the topology/shared API key, or require portal credentials. Only the current authorized authority can request registration; another member device may surface or relay the request but cannot sign it.

The current directory record contains only `type` and `cloudId`, is signed by the authority key, and is immutable after publication. Registration state should be shown independently of cloud membership and mesh health. Directory updates, deletion, key rotation, first-contact verification, publication retries/idempotency, and the exact durable local registration-state representation remain implementation work; do not imply those operations exist yet. See the [portal directory API](../../apps/portal/README.md).

---

## 3. Leased Device Credentials & Desktop Storage

Desktops (macOS, Windows, Linux) vary widely in their hardware security capabilities. DIY PCs and Linux servers frequently lack standardized, accessible TPM APIs or functional OS keychains.

### 3.1. Local SQLite Encryption Keys
Each local SQLite database gets its own unique encryption key, generated locally during cloud creation or device enrollment. Keys are local to that device and are never issued by the Master, included in the topology, or shared with other devices.

- Store each key separately from its SQLite database, using secure OS credential storage or a hardware-backed enclave where available and usable by the background service without an extra user prompt.
- If no suitable OS facility is available, store the key in plaintext in the active OS user's Merka service home with restrictive filesystem permissions. Warn the user during enrollment that this fallback cannot protect against malware running as that OS user or an OS administrator.
- Do not derive the database key from the authority key, device lease, or shared peer API key. The desktop UI does not receive service credentials, and ordinary local use does not add a Merka PIN or passkey prompt.
- Merka services run under the OS account whose access they represent. OS permissions remain the lower bound for access to the database and key.

The shared peer API key is a separate credential. The signed topology that carries it is secret-bearing but is not encrypted by its signature; keep it within the authorized cloud and out of public discovery, logs, and untrusted backups. Its at-rest storage and warning behavior must not be confused with the SQLite encryption-key policy. Neither encrypted SQLite nor OS credential storage protects data from a compromised process running as the same OS user.

### 3.2. Device Enrollment
The following describes enrollment of an additional device into an existing cloud. Desktop-first cloud genesis is a separate bootstrap path: an initial authority cannot obtain approval from an already existing authority. Its initial node authorization, key custody and recovery readiness remain to be designed; do not treat ordinary reachability or an unverified self-issued lease as a completed enrollment.

1. **Join Tailnet:** Before a device is attached to a Merka cloud, the Owner adds it to the cloud's Tailnet. Tailnet membership alone does not enroll the device in Merka or authorize its users.
2. **Key Generation:** During functional setup, the Merka service generates a local Ed25519 device keypair and a unique encryption key for each local SQLite database. The private device key is used for Master-bound requests; database keys are stored separately under section 3.1. Installing `apps/desktop` alone does not currently initialize these credentials.
3. **Pairing Request:** The desktop displays an enrollment QR code containing its public key, local device name, and Tailnet node identifier. The pairing exchange must verify the live Tailnet node identity and prove possession of the Merka device key, binding both to the same pairing session; the identifier in the QR code alone is not proof.
4. **Approval & Leasing:** The current Cloud Authority verifies that the node is on the intended Tailnet and matches the pairing request using both a cryptographic challenge from the desktop and an exact `tailscale whois` / authorized Tailnet node identity match. If verification is unavailable or fails, enrollment remains pending and the Owner is notified. After the Owner confirms the verified device and meets the authority device's authentication requirements, the Cloud Authority signs a **Device Lease** for Master-bound requests and issues the current signed topology and shared peer API key:
   ```json
   {
     "type": "merka.device.lease.v1",
     "cloudId": "urn:merka:cloud:...",
     "devicePublicKey": "...",
     "nodeName": "Living-Room-PC",
     "tailnetNodeId": "node-xyz",
     "issuedAt": 1731110000,
     "expiresAt": 1733702000,
     "capabilities": ["topology.read", "profile.association.propose"]
   }
   ```
5. **Credential Delivery:** The lease and current signed topology, including the shared peer API key, are delivered to the desktop and stored in its service scope. The Master distributes a signed topology revision through the control plane to devices with valid leases; delivery is not atomic, and offline devices may retain an older version until they contact the Master. The topology is a secret-bearing cloud credential, not public directory data. This sequence also applies to other devices attached to the cloud, including additional phones.

### 3.3. Lease Renewal & Revocation
- **Renewal:** Before issuing a new lease, the current authority verifies that the device is not Merka-revoked and that the requesting device still matches the enrolled Tailnet node on the intended Tailnet. Renewal begins when a lease has seven days remaining and occurs during an available authority app-session window. The device signs its Master-bound renewal request with its private device key. Background availability and silent signing on mobile are platform-dependent and must not be assumed.
- **Removal:** For a lost, sold, or compromised device, the Owner selects **"Revoke Device"** using the current authority. The authority removes the device from the next signed topology and issues a new topology version and shared peer API key. Updated peers reject the old topology/key. A peer still partitioned on the prior topology may continue accepting it until it learns the update; this is an accepted limitation. The Master rejects future control-plane requests signed by a revoked device lease.
- **Tailnet follow-up:** Removing a device from Merka does not remove it from Tailnet. Prompt the Owner to remove or restrict its Tailnet access as soon as possible, especially for a compromised device. Where an authorized, reliable Tailnet status source is available, check whether removal or restriction is complete and show the result. Otherwise keep the follow-up visibly unverified and ask the Owner to check in Tailscale; do not report removal as verified merely because the device is offline or unreachable. Notification delivery may be delayed while the phone is unavailable, so retain the outstanding action for the next app session.
- **Tailnet changes:** If Merka learns from an authorized, reliable source that an enrolled node was removed from the Tailnet or no longer matches its enrolled identity, notify the Owner and prevent lease renewal. Prompt the Owner to review and revoke its Merka lease if appropriate; Tailnet removal alone is not a signed Merka revocation. An offline node or a failed lookup is an unknown status, not proof of removal.
- **Topology refresh:** When a peer rejects a request with an `OLD_TOPOLOGY` response, the device may request the current signed topology from that peer for one hour after the new topology was issued, but only when the shared peer API key is unchanged. The old version/key can be used only for this refresh endpoint during the window, not for ordinary peer RPC. If the key changed or the window expired, the device contacts the Master directly. A peer response triggers refresh only; it is not itself authority to change cloud state or erase local state.
- **Expired lease, grace period, and self-detach:** Lease expiry does not invalidate the shared peer API key at other devices. If an `OLD_TOPOLOGY` response requires a Master refresh after the device lease has expired, the service immediately attempts recovery with the Master. If the Master is unavailable, a fixed 72-hour grace period starts at the first failed recovery attempt. During grace, the service retries at least hourly, independent of whether the local UI is open. It displays a warning with the deadline, latest attempt, and instruction to bring the Master online whenever the device UI is accessed. A narrow lease-expiry exception allows the stored device signing key to authenticate only a request for the current topology and renewal of that same device's lease; the Master verifies the device remains enrolled and not revoked, proof of key possession, and the enrolled Tailnet identity. This exception grants no profile-association, topology-change, or other control-plane authority. A successful recovery ends the grace period. A response confirming revocation does not qualify for recovery. If no recovery succeeds within 72 hours, the compliant service stops cloud communication and removes that cloud's Merka-managed state: topology and peer key, device key and lease, per-database encryption keys, cloud/profile databases and journals, indexes, caches, and cloud-scoped logs. It can later rejoin only through the standard new-device enrollment flow. A temporary network failure while the lease is valid must not trigger self-detach. Self-detach does not delete original files or folders selected by the user, other clouds' data, or the installed Merka service; secure forensic erasure from flash storage cannot be guaranteed.
- **Offline limitation:** Devices on the same older topology may continue to communicate with one another until they learn a newer topology. Since peers use a shared key, they cannot enforce another device's individual lease expiry; a device whose topology is still accepted by peers may continue peer RPC after its lease expires. A compromised device can ignore self-detach when a refresh is required and continue using an old topology with peers that have not updated. Devices cannot know that a newer topology exists unless they encounter a peer with it or reach the Master. Merka cannot recall data already obtained by a device.
- **Containment and recovery:** Section 6.4 describes how to assess authority-key rotation and reissue credentials to the remaining devices after a suspected compromise.

### 3.4. Signed Topology & Peer API Authentication
The current Cloud Authority (the **Master**) signs a versioned topology for each cloud. It contains the `cloudId`, monotonically increasing topology version, enrolled-device roster, active shared peer API key, and signed issuance time. The Master signing key is never included. The signed topology and API key are distributed only to enrolled devices; the public discovery directory remains a locator and must not receive them.

For routine peer RPC, a device sends the active shared API key and topology version. The receiver verifies the topology signature against its pinned authority public key, checks that the request version matches its current local topology, and verifies the API key. If the request is older, it rejects ordinary RPC with `OLD_TOPOLOGY` and the receiver's current version. For one hour from the new topology's signed issuance time, the requester may use its previous topology version and key only on a topology-refresh endpoint, and only if that key is identical to the current topology's key. The peer returns the current Master-signed topology; the requester verifies its signature and strictly increasing version before applying it. If the key changed or the one-hour window elapsed, peer-assisted refresh is refused and the requester contacts the Master directly. A peer with an older local topology must not downgrade to a newer request; it must refresh itself. Key rotation is required for revocation or any change that must immediately invalidate existing peer credentials. The Master does not rely on peer-to-peer relaying to deliver a changed API key. There is no per-connection device challenge for this path.

All devices holding the same current topology can use the shared key and therefore impersonate one another for peer traffic. Device IDs on this path are untrusted claims; logs must not present them as cryptographically verified attribution. The key authenticates membership in a topology epoch, not an individual device, local OS user, or authority. Cloud-wide access follows device membership; local private data remains subject to the OS-user boundary and native filesystem permissions. Merka has no cloud-side profile roles or permission grants. A shared key or device lease alone cannot change the topology or a Master-approved profile association.

Master-bound control-plane requests use a separate device key and Device Lease. The device proves possession of its private key by signing the request; the Master checks the signature, lease validity, revocation state, and request type. This path supports topology retrieval, lease renewal, profile-association requests, and other explicitly defined Master operations. During the 72-hour stale-topology recovery grace only, an expired lease may authenticate the narrowly scoped topology-refresh and same-device lease-renewal request described above. This exception cannot authorize profile-association changes or other Master-bound operations. A profile association changes only after an authorized user approves it in the Master UI and the Master signs the resulting association record.

---

## 4. Member Profiles, Local Accounts & Data Isolation

Merka profiles are cloud-local identity/context records. A profile does not have cloud-side roles, capability grants, or per-profile content permissions. The only profile-level control is the Master-approved association between a local OS-user profile and a Merka profile. This association selects the local context; it is not a credential and does not change cloud membership or grant/restrict access to cloud data.

### 4.1. OS-Profile Association

- Each OS user's Merka home generates a unique temporary identifier, such as a UUID. The identifier is not secret and is not an authentication credential.
- The Master approves and signs the association between that OS-user identifier and a Merka profile. The association is replicated through Yjs and verified against the current authority.
- On desktop, authenticated OS-user context identifies the active association. On mobile, the app's active platform user context selects the associated Merka profile.
- Recreating an OS account or changing its association requires a new Master-approved association. Removing an association does not revoke the device's cloud membership; device revocation remains a separate topology operation.
- No additional Merka password, PIN, or profile-authorization prompt is required for ordinary local use. Platform authentication may still be used for sensitive authority operations.

### 4.2. Local Data Isolation

By default, each OS user runs Merka within that user's OS permissions and per-user service home. Private memory, chats, indexes, and other local context remain separated by those OS boundaries. The user's agent indexes only selected sources accessible to that user, including shared/device-wide locations they explicitly choose; it does not scan other OS-user profiles by default. Selecting content for a cloud operation does not create per-profile access-control rules. Cloud-wide data is available according to device membership, not profile roles. Optional machine-service mode is an explicit alternative and requires a durable, protected local authorization record for each user's selected roots; service installation or administrator consent is not a substitute for the user's indexing consent.

Each local SQLite database also uses its own device-local encryption key as described in section 3.1. Encryption and OS permissions protect stored local data to the extent supported by the platform; they do not protect against a process or administrator with access to that OS user's files. Merka does not create signed profile assertions or apply per-profile role/capability checks to cloud queries.

---

## 5. Master-Approved Profile Association

The Master approves the association that lets a local OS-user context select a Merka profile. This is the only profile-level control; there are no profile roles, grants, content scopes, or cloud-side profile permissions.

1. The local Merka installation generates or reads the OS user's Merka UUID from that user's service home.
2. The user selects the intended existing Merka profile in the Master UI and reviews the OS-user identifier and target device.
3. The Master approves and signs the association record. The device authenticates its request to the Master using its device key and valid lease.
4. The record is synchronized through Yjs. Nodes apply it only after verifying the Master signature; CRDT convergence distributes the association but does not approve it.
5. Local service startup uses the authenticated OS principal to select the approved association. No separate profile login or authorization step is performed.

Changing or removing an association requires Master approval. This changes which Merka context the OS user selects; it does not revoke the device, alter another profile's access, or change the shared peer API key. Device enrollment, revocation, topology changes, authority handover, and recovery remain separate Master-authorized cloud operations. The exact association record schema and behavior for local profile data when an association changes remain to be defined.

---

## 6. Authority Key Custody & Device Recovery

Mobile-first custody is recommended, but authority may start on a desktop. The phone examples below describe the mobile path, not a requirement to have a phone. Desktop-specific key protection, Owner confirmation and authentication, bootstrap of the first device, backups, handover and recovery are open design work; do not claim a desktop authority is recoverable until an actual recovery path is configured and verified.

### 6.1. Hardware Enclave Storage
The desired design uses platform hardware-backed keys and user authentication where supported. The signing algorithm, hardware generation, biometric policy, backup, and restoration capabilities must be validated separately on iOS and Android. A non-exportable hardware key cannot simply be assumed to synchronize or be restored into a new enclave; the recovery design must explicitly account for that distinction.

### 6.2. Scenario A: Planned Device Upgrade (Phone A $\to$ Phone B)
When the user purchases a new phone and both the old and new devices are operational:
1. **Key Generation:** Phone B joins the intended Tailnet before being attached to the cloud. Merka is installed on Phone B, generating a new platform-supported authority keypair (`PhoneB_PubKey`); pairing verifies its Tailnet identity and binds it to proof of possession of the new key as in section 3.2.
2. **Pairing Session:** Phone B generates a high-entropy ephemeral pairing QR code.
3. **Biometric Authorization:** Phone A scans the QR code. The user authenticates via FaceID/fingerprint.
4. **Handover Certificate:** Phone A signs a **Cloud Authority Handover Record**:
   ```json
   {
     "type": "merka.authority.handover.v1",
     "cloudId": "urn:merka:cloud:...",
     "oldAuthority": "PhoneA_PubKey",
     "newAuthority": "PhoneB_PubKey",
     "transferredAt": 1731110000,
     "signature": "..."
   }
   ```
5. **Propagation:**
   - Phone B broadcasts the handover record to all enrolled nodes over the Tailnet mesh.
   - The public discovery portal may publish a discovery-only metadata update, but that update is not required for, and does not replace, Merka's cryptographic authority handover.
   - The `cloudId` remains the genesis identity; the verified handover chain identifies the current authority. Phone A removes its authority credentials and transitions to an ordinary participant or is decommissioned.

### 6.3. Scenario B: Sudden Loss / Destruction Recovery
For mobile custody, the Cloud Authority key is hardware-backed where the platform supports it, protected by the mobile device's normal biometric/device authentication, and optionally encrypted by the platform backup mechanism. Merka must validate restoration behavior separately for iOS and Android and must not assume a non-exportable hardware key can migrate to a new enclave.

If the authority device is lost or destroyed, recovery uses a pre-approved multi-device quorum. Before activation, the Owner designates a configurable set of recovery devices and defines the required approval threshold. The default policy is approval by at least two distinct pre-approved devices, but a cloud may configure a larger threshold. Recovery requires a signed quorum transition that preserves the genesis `cloudId`, authorizes a replacement authority key on a supported device, and revokes the lost authority. The transition must not rely on import of the lost non-exportable key. Desktop recovery-device enrollment and authority-key custody require a concrete implementation design.

Encrypted platform backup may restore recoverable key material after a normal device upgrade, but it is not a substitute for the cloud-level recovery quorum. Loss of all approved recovery paths may make cloud administration unrecoverable; Merka must expose that state clearly during setup.

### 6.4. Scenario C: Compromised Desktop and Authority Rotation
1. **Contain:** Revoke the desktop as in section 3.3 using an uncompromised authority. If its authority key may be compromised, recover an authority through the pre-approved quorum before issuing authority-signed revocation; do not rely on the compromised key. Review recent topology and profile-association changes, and inspect other credentials or data the device could access. Remove its Tailnet access separately.
2. **Assess authority exposure:** A compromised desktop holding only a device lease does not necessarily expose an authority key held elsewhere; device leases are not authority keys. If the compromised desktop holds the authority key, treat that key as potentially exposed. If the current authority remains trusted and the Owner wants precautionary rotation, generate a new authority key on a supported device and sign a handover using the current key. Maintain the genesis `cloudId` and distribute the verified transition through the Merka mesh. Peers accept the new authority only through the verified transition, not merely because the desktop or portal presents a new key.
3. **Reissue remaining credentials:** The new authority revokes or supersedes old leases, then issues new time-limited leases only to verified, non-compromised devices after the Tailnet checks in section 3.3. It also signs a new topology and rotates the shared peer API key. Updated peers reject the old topology/key; peers still partitioned on the old version retain the documented stale-topology limitation. Re-enrollment or new device keypairs may be needed where device-key exposure is suspected. Do not renew or reissue credentials for the removed device. Rotate other exposed secrets separately as appropriate.
4. **Account for offline peers:** Notify devices to synchronize the authority transition, new topology and rotated peer API key. A peer still on the prior topology may continue accepting that epoch until it receives the update. Lease expiry prevents ordinary Master-bound requests, not peer RPC under an accepted topology; if an older device needs a Master refresh after its lease expires, it gets the documented 72-hour refresh-only recovery grace before compliant self-detach. A compromised device can ignore that local rule while peers still accept its old topology.

If the current authority key itself may be compromised, a transition signed only by that key cannot distinguish the Owner from an attacker. Use the pre-approved recovery quorum from Scenario B. Rotation and lease reissuance cannot undo prior access or guarantee immediate isolation from offline peers.

---

## 7. Tailnet Role & Separation of Concerns

Tailnet provides essential networking infrastructure, but is strictly isolated from application authorization:

```mermaid
graph LR
    subgraph NetworkLayer["Transport Layer (Tailnet / WireGuard)"]
        direction TB
        NL1["NAT Traversal & Hole Punching"]
        NL2["Point-to-Point WireGuard Encryption"]
        NL3["Network Peer Reachability & Stable IPs"]
        NL4["tailscale whois (Machine / Node verification)"]
    end

    subgraph AppLayer["Application Layer (Merka Trust Chain)"]
        direction TB
        AL1["Signed topology, shared peer key & device leases"]
        AL2["Member Profiles (Parents, Kids, Local Users)"]
        AL3["CRDT State Sync & Vector Query Authorization"]
        AL4["Local OS File Access (Native Permissions)"]
    end

    NetworkLayer -->|"Carries Encrypted Packets"| AppLayer
```

- **WireGuard handles transit security:** Prevents eavesdropping, tampering, and public IP exposure across the WAN.
- **Merka handles data boundaries:** Enforces current topology membership and local OS-user isolation on uncompromised nodes. There are no cloud-side profile roles or permission grants. Peers that have received a newer signed topology reject ordinary requests using the old topology even if the device remains connected to the Tailnet.

### 7.1. Desktop Service Interfaces

The desktop UI and Merka service for the same OS-user context are cooperating components. The service retains long-term cloud credentials and serves the Workspace UI locally; ordinary use does not introduce a separate Merka PIN or passkey. Service interfaces are limited to loopback and intended cloud-facing interfaces to authorized Merka peers; an arbitrary Internet interface is not implied.

Loopback alone does not identify a caller or enforce the OS-user boundary. In addition to per-user OS-protected IPC, the selected application-level gate is a versioned **Tauri-to-service key** embedded in the deployment packages for the Tauri app and its Merka service. Each key has a key ID; the service accepts the current key generation and the two immediately preceding generations to tolerate supported UI/service update skew. Bootstrap manages the desktop shell and delivers or updates `agent-core`; `agent-core` will reconcile its approved managed-service and extension packages in the background. Every update must still be verified against a publisher-signed release manifest; build-provenance attestations and hashes alone do not make arbitrary update payloads trustworthy. A future official Merka CLI must be explicitly packaged with an accepted key generation before it can use this interface. The initial release set and versioning rules are in [ADR 0002](../decisions/0002-release-artifacts.md).

This key is separate from the topology's shared peer API key, device key, Device Lease, and short-lived Workspace session credential. It is an application-level caller gate, not a per-installation identity or an OS security boundary; a deployment-embedded shared key can be extracted from its package. The design does not claim resistance to compromise of the same OS user. No separate cloud profile authorization or login is part of local UI-to-service session establishment: the Master-approved association between the active OS-user profile and a Merka profile selects the local context.

The intended hybrid local-session design is:

1. **Establish local context.** Use a narrow per-user IPC channel (for example, Unix-domain sockets with peer credentials on macOS/Linux or named pipes with explicit access controls on Windows). Validate the Tauri-to-service key generation as well as the OS principal, and select the Merka profile already associated by the Master with that OS-user profile. Do not treat the OS UUID as a secret or introduce a second profile-authorization step. Verify service identity and validate exact OS-specific behavior before implementation.
2. **Open Workspace.** After establishing that context and verifying compatibility, the native component requests a short-lived workspace session and opens the service-delivered UI. The browser/WebView cannot use OS socket credentials directly: the session needs a temporary credential managed by the browser or WebView and validated by the service. It must not be a device or authority key, a long-lived cloud secret, or a token in a URL or logs. The Tauri-to-service key must never be exposed to renderer or web content. If cookies are used, use host-only cookies with appropriate `HttpOnly`, `SameSite` and transport protections; cookies are not isolated by port, so the local origin and competing services need explicit consideration. Define a secure, one-time bootstrap exchange, expiration and revocation before implementation; do not auto-authorize a browser simply because it can reach loopback.
3. **Authorize remote access separately.** An authorized Merka device can access the service while the Desktop window is hidden if the tray/menu-bar app and its per-user agent are still running. Explicitly quitting Desktop or logging out stops that runtime; an explicitly installed machine-service mode has a separate lifetime. For routine peer RPC, verify the current topology version and shared API key; do not claim that this identifies the individual device. For requests to the Master, verify the device signature, lease, Tailnet identity, and permitted request type. Establish a local OS-user context through the local session flow or define remote user context separately. A local OS session, a local browser cookie, or Tailnet reachability alone must not grant remote access.
4. **Protect sensitive operations.** Require clear confirmation and appropriate authority authorization for enrollment, authority changes and other sensitive actions. Where supported, platform authentication may strengthen those approvals; the precise operation-bound verification and fallback are still to be designed.

For browser and WebView requests, require an authorized session and enforce permitted `Host` and `Origin` values, CSRF protection for state changes, restricted CORS, and WebSocket origin checks. Do not use GET requests for state changes. Apply these checks to local and remote web entry points, with the appropriate explicitly configured origin for each. Defend against DNS rebinding and cross-origin embedding, restrict untrusted navigation and content, and mitigate XSS; an XSS in trusted UI can defeat browser-session protections. `Host` and `Origin` headers are not authentication for native processes, which can forge them. Browser protections vary by platform and must not be assumed to block all requests to localhost.

OS-protected IPC can separate different OS users and prevent an unrelated website from obtaining the local session through that channel. The deployment key raises the bar for callers that do not possess the supported package credential, but it does not reliably distinguish a malicious process already running as the same OS user, or an OS administrator, from the legitimate app. Treat same-user compromise and compromised service-delivered UI as explicit residual risks; do not claim these mechanisms protect data already accessible to a compromised account.

The local session design, platform adapters, remote browser flow and web defenses are architecture proposals, not implemented behavior. See [desktop-first setup](desktop-first-setup.md) for the intended desktop experience.

---

## 8. Adopted Security Decisions

1. **Authority custody:** Mobile-first creation and custody are recommended; desktop-first creation and custody are supported. On mobile, the Cloud Authority key is hardware-backed where supported, protected by normal device authentication, and may use validated encrypted platform backup. Backup availability and enclave migration are platform-specific and must be tested rather than assumed. Desktop key protection, authority authentication and recovery remain open design work.
2. **Authority recovery:** Sudden loss or compromise uses a pre-approved multi-device recovery quorum. The quorum authorizes a replacement authority, preserves the genesis `cloudId`, and revokes the lost authority. The default threshold is approval by two distinct approved devices, configurable by the cloud.
3. **Device lease format:** Use an Ed25519-signed COSE/CWT device lease, the CWT-style equivalent of a compact signed credential, stored in `@merka/core` with an exact versioned schema. The default lifetime is 30 days. Leases authorize Master-bound control-plane requests, not routine peer RPC.
4. **Lease claims:** A lease binds `cloudId`, device public key, node name, Tailnet node identity, issued-at and expiry times, a unique lease identifier, control-plane request permissions, and the issuing authority key identifier. A request must also prove possession of the device private key. Revocation and authority epoch are checked independently from lease expiry.
5. **Renewal:** Begin renewal when seven days remain. Renewal requires the authority to verify lease status and an exact Tailnet node identity match; the device signs its request. It is app-session based rather than an assumed silent background process. An expired lease cannot authorize ordinary Master-bound requests. If an expired-lease device later receives `OLD_TOPOLOGY`, it may make only a topology-refresh and same-device lease-renewal request during the fixed 72-hour recovery grace; if recovery fails, it self-detaches and must use the standard new-device join process.
6. **Profile association:** The sole profile-level control is the Master-approved association between a local OS-user profile and a Merka profile. It selects local context but carries no roles, capabilities, grants, or cloud-side content permissions.
7. **Authority changes:** Yjs distributes Master-signed topology and profile-association records. CRDT convergence transports and merges records but does not approve changes; nodes verify the Master signature and monotonically increasing topology or association revision.
8. **Offline revocation and topology staleness:** A newly signed topology removes revoked devices and rotates the shared peer API key. Peers that have received it reject older topology versions for routine RPC. For one hour after issuance, a peer may provide the current signed topology to a stale peer only if the shared key is unchanged, and only through the topology-refresh endpoint. A key rotation disables this grace and requires direct Master refresh. Devices partitioned together on an older version may continue communicating until they learn the update; this limitation is accepted. If direct Master refresh is required but the lease has expired and the Master is unavailable, a 72-hour grace allows hourly, refresh-only retries; failure to recover by the deadline triggers compliant self-detach and removal of its Merka-managed local state. Lease expiry alone does not stop peer RPC while the topology is still accepted. A compromised device can ignore this local rule while old peers still accept its topology.
9. **Pairing:** Pairing and renewal require both a cryptographic possession challenge and an exact match against an authorized Tailnet node identity. A QR code or network reachability is insufficient evidence.
10. **Desktop local access:** Once the service has a topology and cloud credential accepted by its peers, a person using an authorized OS-user context can prompt the local Agent and review output without a separate Merka PIN or passkey. The Master-approved OS-user-to-Merka-profile association selects local context; no additional cloud profile-authorization step is part of local UI session establishment. OS permissions and the authenticated local IPC session enforce the local OS-user boundary. Sensitive cloud-wide actions still require applicable authority approval.
11. **Authority and discovery:** The portal or public discovery directory is a public locator and metadata channel, not the cloud authority and not a source of policy truth. Merka cloud state and authorization remain in the devices and signed local/cloud repositories. Authority handover is distributed cryptographically across participating Merka nodes rather than requiring discovery-record rotation to be a root-of-trust event.
12. **Local profiles:** A profile identifies local user context. Each OS user's Merka home has a temporary UUID/API-like identifier, and the Master approves its association with a Merka profile. This mapping is not a credential or permission grant; there are no profile scopes to provision.
13. **Offline operation:** A device can continue local work using its existing OS-user context while offline. A new or changed profile association requires Master approval and cannot be made effective from a local provisional overlay.
14. **Association conflict handling:** Master-signed association records include a monotonically increasing revision. Nodes reject invalid signatures and stale revisions; Yjs convergence alone does not approve or supersede an association.
15. **Shared peer credential:** The Master signs and distributes a versioned topology containing one active shared peer API key. All devices holding that topology may impersonate one another for routine peer traffic. Individual device attribution and per-device peer revocation are intentionally not guaranteed; the shared key cannot sign topology or profile-association changes.
16. **Local database keys:** Each local SQLite database gets its own key, generated on the device during cloud creation or enrollment. It is stored separately in secure OS storage or a hardware-backed enclave where available and usable without prompting; otherwise it is stored in plaintext with restrictive per-user permissions and the user is warned during enrollment. This does not protect against same-user malware or an OS administrator.
17. **Self-detach after expired lease blocks refresh:** Lease expiry blocks ordinary Master-bound control-plane requests, not peer RPC under a topology peers still accept. If an `OLD_TOPOLOGY` rejection requires a Master refresh and the device lease has expired, the service allows a fixed 72-hour grace with hourly, refresh-only Master retries and warns the user when the device UI is accessed. If recovery does not succeed by the deadline, the compliant service removes its Merka-managed cloud data and credentials and may rejoin only through standard new-device enrollment. Peers cannot enforce another device's lease expiry while using the shared API key, and a compromised device may ignore self-detach. This does not delete original user files, and forensic erasure from flash storage is not guaranteed.
18. **Peer topology refresh grace:** For one hour after a signed topology update, a peer may return the current signed topology to a requester presenting the prior version only when the shared peer API key is unchanged. The prior version is accepted only for that refresh endpoint, never for ordinary peer RPC. Any revocation or other change that must invalidate existing peer credentials rotates the shared key and disables this peer-refresh grace.
19. **Tauri-to-service key:** The Tauri app and service share a versioned deployment-package key for local IPC, with key IDs and a service key ring accepting at most the current and two preceding generations for update compatibility. The Tauri app orchestrates service updates, which must verify publisher-signed release metadata independently. The key is distinct from all cloud credentials and is not protection against same-OS-user compromise.

## 9. Open Implementation Details

1. Finalize the exact COSE/CWT lease and signed topology schemas, canonical serialization, signatures, key epochs, expiry behavior, and `@merka/core` validation API.
2. Specify the default and maximum recovery-quorum threshold, recovery-device classes, and member authentication requirements.
3. Define the Master-signed OS-profile association record schema and revision/conflict behavior.
4. Define topology, device revocation, association, and authority-handover record schemas.
5. Specify renewal delivery, failure, and retry behavior across desktop and mobile.
6. Validate platform-specific secure storage/enclave use for SQLite keys, including unattended service startup and restart. Implement the accepted plaintext fallback with restrictive per-user permissions and an enrollment warning; do not add a PIN for ordinary use. Define at-rest protection and restart access for the separate device signing key.
7. Define audit record schemas and retention rules for profile associations and cloud authority actions. Capture transport-observed ingress origin where available as an investigative clue, not verified device attribution.
8. Define UUID regeneration, duplicate-association, OS account recreation, reinstallation, and association-removal behavior.
9. Define desktop-first genesis and initial node authorization, authority key custody and Owner authentication, recovery readiness, and verified desktop-to-mobile and mobile-to-desktop handover. Preserve the genesis `cloudId` and require verified authority transitions; do not assume phone key custody properties apply on desktop.
10. Specify and validate OS peer identification, server identity, profile binding, one-time workspace session bootstrap, browser and WebSocket protections, and session expiry and revocation across supported platforms. Specify remote browser authentication separately; test against cross-origin requests, DNS rebinding, other OS users and unavailable identity information.
11. Define platform-authenticated sensitive approvals, operation binding and fallback behavior; evaluate whether a separate Merka-managed password or passkey is needed for any distinct login. Do not introduce a new ordinary-use prompt by default.
12. Specify shared API-key generation, storage, delivery, rotation, logging redaction, topology-version mismatch responses, and the direct-to-Master refresh flow. Define and test the one-hour peer topology-refresh endpoint, signed issuance-time handling, and refusal when the key changes. The topology is signed but not confidential.
13. Implement and validate the 72-hour stale-topology recovery grace: attempt Master recovery immediately and hourly; allow an expired lease to authorize only current-topology retrieval and same-device lease renewal after verifying device possession, enrollment/revocation state, and Tailnet identity; show the remaining time and retry state in the local UI. Validate how an online Master can perform this recovery under platform key-custody constraints; do not assume unattended mobile signing. If recovery fails by the deadline, remove the cloud's topology/API key, device key/lease, per-database keys, cloud/profile databases and journals, indexes, caches, and cloud-scoped logs; notify the user and require standard re-enrollment to rejoin. Preserve user-selected source files, other clouds' data, and the installed service. Do not promise forensic erasure from flash storage.
14. Define at-rest protection and restart access for the shared peer API key and device signing key, and validate topology delivery/acknowledgement and API-key rotation during partial connectivity.
15. Define backup and restore for each device-local encrypted database, including how its non-shared key is recovered or when the data must be re-created after device loss.
16. Define and implement device status tracking as described in [Device status tracking](device-status-tracking.md): Yjs-replicated per-device timestamps at 50–70 second randomized intervals, a three-minute freshness threshold, local mesh reachability, and separate service-readiness indicators. Presence uses the existing topology and Tailnet protections, with no additional per-heartbeat signature or sequence counter. Preserve the accepted lack of verified peer attribution; append-only sensitive-state logs and transport-observed ingress origin, where available, may help investigation but do not prove which device authored a change.
17. Define Tauri-to-service IPC key format, key IDs, package generation, current-plus-two-previous compatibility, retirement behavior, and update sequencing. Validate publisher-signed service-update metadata independently from the IPC key. Keep the key out of renderer content, logs, URLs, and cloud topology.

## References

- [OWASP CSRF prevention](https://cheatsheetseries.owasp.org/cheatsheets/Cross-Site_Request_Forgery_Prevention_Cheat_Sheet.html)
- [MDN same-origin policy](https://developer.mozilla.org/en-US/docs/Web/Security/Defenses/Same-origin_policy)
- [Linux UNIX-domain sockets](https://man7.org/linux/man-pages/man7/unix.7.html), [Apple `getpeereid`](https://developer.apple.com/library/archive/documentation/System/Conceptual/ManPages_iPhoneOS/man3/getpeereid.3.html), and [Windows named-pipe security](https://learn.microsoft.com/en-us/windows/win32/ipc/named-pipe-security-and-access-rights)
