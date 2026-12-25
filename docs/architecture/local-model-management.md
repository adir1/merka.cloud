# Local model management

**Status:** Proposed, not implemented. Starter models and resource policy require validation.

## Architecture and engines

`agent-core` coordinates selection, approval, routing and supervision. The isolated `inference-service` executes models; Workspace displays management flows. Tauri does not download weights or run inference. Mobile adapts the catalog and selection rules to `llama.rn`, platform storage and lifecycle.

| Engine | Role | Artifact and platform |
| --- | --- | --- |
| **llama.cpp via `node-llama-cpp`** | Initial desktop baseline in the Bun inference service. | GGUF; CPU and supported Metal, CUDA or Vulkan backends on macOS, Windows and Linux. |
| **[MLX LM](https://github.com/ml-explore/mlx-lm)** | Optional future Apple Silicon engine, subject to packaging and comparison. | MLX-compatible weights; its example HTTP server is [not recommended for production](https://github.com/ml-explore/mlx-lm/blob/main/mlx_lm/SERVER.md). |
| **[vLLM](https://docs.vllm.ai/en/stable/getting_started/installation/gpu/)** | Optional future engine for capable, potentially shared inference nodes. | Compatible model/runtime combinations on supported Linux hardware; Windows requires WSL or a separate solution. [vLLM-Metal](https://github.com/vllm-project/vllm-metal) uses MLX on Apple Silicon. |

Bun hosts the service; it is not the engine. The current architecture retains three Bun processes. MLX or vLLM require a separately supervised runtime, potentially with workers; additional processes and dependencies need an explicit topology decision. Do not load an engine into `agent-core` or assume desktop model support implies mobile support.

The engine contract covers capabilities, readiness, load/unload, streaming, cancellation and errors. Negotiate features such as tools and structured output; “OpenAI-compatible” does not guarantee identical semantics. Report interrupted streams rather than silently replaying or sending them outside the cloud.

## External-provider configuration and fallback

External inference is disabled by default. OpenRouter is the initial supported external provider; additional providers require their own credential handling, pricing, and limit validation. The feature remains unavailable until the active OS user configures it in Desktop Settings:

- Select the provider and model, enter its API key, explicitly enable **Allow automatic fallback**, choose a positive monthly spending cap in USD, and set a maximum total token count per request. A $0 monthly cap disables provider requests and is the default.
- Desktop hands the API key directly to `agent-core` over authenticated per-user IPC. The service stores it in the OS secure credential store; the UI retains only a masked configured/unconfigured state. If secure credential storage is unavailable, fail closed and keep external inference disabled. Never write the key to a plaintext file, logs, URLs, cloud topology, Yjs state, prompts, or ordinary backups. Provider settings and the usage ledger are per OS user and are not synchronized between devices.
- Before enabling the feature, explain that the provider receives request text and the conversation context needed for inference. Do not send indexed file contents unless the user approves that content for the specific request. Never send Merka credentials, provider credentials, or tool credentials to the model. External inference cannot execute local tools; any proposed tool call is rejected.
- Try the local model and an authorized reachable Merka inference node first. Automatic external fallback is allowed only after `agent-core` confirms those routes are unavailable or cannot accept the request, and only before any response content has been emitted. The settings opt-in is the user's standing authorization for this behavior. Show that external fallback may occur in the UI and identify the provider when it does.
- Never fall back for an invalid request, authorization or policy denial, safety rejection, user cancellation, an uncertain request timeout, or a request that has emitted partial output. Make at most one external attempt for a request; do not silently retry another external provider or replay a failed external request. If the external provider fails or limits are reached, surface the failure and leave the request incomplete.

Enforce these initial usage limits in `agent-core`:

1. The user-selected monthly USD cap applies to requests made by this Merka service home and resets at 00:00 UTC on the first day of each calendar month. Show usage and warn at 80%; deny a request when its maximum projected charge would exceed the remaining allowance. A $0 cap denies all external requests.
2. Limit external requests to one in flight per service home and at most 4,096 total input-plus-output tokens per request by default. The user may set a lower ceiling. Reject requests that exceed the configured token ceiling or the selected model's context limit.
3. Before sending, reserve the maximum projected charge for the request using the selected provider/model's current published rates and the configured token ceiling. Serialize reservations so concurrent work cannot exceed the remaining local allowance. If current rates or usage cannot be established, deny the request. Reconcile a completed response against reported usage and release unused reservation; when delivery status or billable usage is uncertain, retain the full reservation until reconciled rather than retrying.
4. The local ledger limits only requests made through this service home; it cannot account for the API key being used elsewhere or guarantee the provider's final invoice. Use a provider-side hard spending limit as a second boundary where available, and explain this limitation in Desktop Settings. Do not present the local estimate as a guaranteed invoice ceiling.

These are requirements for future Desktop Settings and service behavior, not implemented functionality. A missing key, zero budget, unavailable secure credential storage, unknown pricing, or exhausted limit must result in no external request—not a silent default, provider switch, or unmetered fallback.

## Starter model tiers

These are **evaluation candidates**, not proven best models. Both repositories list Apache-2.0. Sizes are not memory requirements.

| Tier | Candidate | Initial llama.cpp artifact | Use |
| --- | --- | --- | --- |
| **Simple** | [Qwen3-4B](https://huggingface.co/Qwen/Qwen3-4B-GGUF) | `Qwen3-4B-Q4_K_M.gguf`, 2,497,280,256 bytes | Default for everyday text and lower-resource devices. |
| **Advanced** | [Qwen3-8B](https://huggingface.co/Qwen/Qwen3-8B-GGUF) | `Qwen3-8B-Q4_K_M.gguf`, 5,027,783,488 bytes | User-selected option for more demanding text tasks where it fits. |

Sizes and filenames come from the upstream [4B](https://huggingface.co/api/models/Qwen/Qwen3-4B-GGUF/tree/bc640142c66e1fdd12af0bd68f40445458f3869b?recursive=true&expand=true) and [8B](https://huggingface.co/api/models/Qwen/Qwen3-8B-GGUF/tree/7c41481f57cb95916b40956ab2f0b139b296d974?recursive=true&expand=true) revisions, reviewed November 2026. Merka has not benchmarked or security-reviewed them; investigate conflicting upstream scan status and warnings before approval. Other engines need independently verified artifacts: GGUF is not MLX format, and vLLM's [GGUF support is experimental](https://docs.vllm.ai/en/stable/features/quantization/gguf/).

Recommend Simple by default; offer Advanced for explicit selection. Download only with approval. If a requested tier is unavailable, explain why rather than silently switching; if only Advanced fits, offer it.

## Selection algorithm

Run locally per tier and workload; never send hardware or prompts to the catalog. Initially evaluate **one active model, one concurrent request and a 4,096-token total context**. This is a starting configuration, not a performance guarantee.

1. **Collect candidates.** For downloads use the newest verified, unexpired catalog. For installed models, the last verified snapshot may be used offline with its age shown. Filter by tier, workload, engine/version, OS/architecture, backend, format, features, license and gating; exclude known revoked entries. A missing engine is eligible only if a verified compatible package exists; installation requires approval.
2. **Check memory.** Require evidence for the exact artifact, engine/version, backend, context and concurrency: peak additional system memory and, for discrete GPUs, GPU memory, including load, runtime and KV cache. Unknown evidence or available capacity means **not verified to fit**. Compare each requirement with **80% of currently available** memory in that pool; this proposed margin is not a guarantee. Count unified memory once; account for already allocated memory without counting it again, and do not assume a running model can be unloaded.
3. **Check disk.** Require free space for remaining model/engine files and any separate temporary copies, plus **1 GiB** reserve. Preserve the old working model during replacement; recheck resources before loading.
4. **Choose.** Select the lowest curated preference rank for the tier and platform; break ties by lower estimated peak system memory, then lexicographic artifact ID. Ranks use comparable task-quality and performance evidence. Show the engine, model, source, estimates and uncertainty; allow an alternative that passes the same checks.
5. **Handle failure.** If none fits, explain the missing capacity, compatibility or evidence and offer another supported tier or authorized remote route. External fallback follows the explicit settings and usage policy above. Report load failure, memory pressure or eviction; never silently use an external provider.

Example: with 8 GiB available unified memory, the limit is 6.4 GiB. A **hypothetical** 5 GiB estimate passes; 7 GiB fails. All other checks still apply.

## Catalog, installation and offline use

The Merka.cloud website publishes a signed, versioned static snapshot, separate from the cloud registry. Entries specify tier/rank, workload, source, pinned revision, file sizes/digests, license/gating, quantization, engine/backend compatibility, resource estimates, benchmark conditions, evidence date and advisories. Merka reviews provenance, quality and safety; it need not host weights.

Authenticate snapshots using a separately trusted Merka signing key; reject invalid, expired or rolled-back metadata for downloads. HTTPS and a hash from the download host alone are insufficient. Treat models and templates as untrusted; never execute repository code or silently enable `trust_remote_code`. Pin and verify engine packages and dependencies.

After approval, download into staging, verify all files and atomically activate only a complete compatible set. Show progress and errors, support cancellation/retry, and retain the working model until replacement succeeds. Never silently download at engine startup. Use the active OS user's `~/merka/models/` or `%USERPROFILE%\merka\models\`; access is scoped to the service home. Mobile storage and eviction require platform-specific design.

An installed, verified compatible model can run offline. Show snapshot age and known advisories; an expired snapshot cannot authorize new downloads. Without installed weights, report that connectivity or another verified acquisition path is needed. Download hosts see connection metadata and requested files; show the source and account requirement. External inference requires explicit Desktop Settings configuration and follows the data and usage limits above.

## Before implementation

- Publish and sign the schema and establish freshness, rollback, incident and key-rotation procedures.
- Validate the two starter artifacts, engines and licenses; measure memory, quality, latency and responsiveness on supported hardware at the stated context and concurrency. Revisit the 20% and 1 GiB reserves using evidence.
- Define authenticated engine IPC, runtime packaging and crash recovery; vLLM's [API key does not protect every endpoint](https://docs.vllm.ai/en/stable/serving/online_serving/openai_compatible_server/). Prevent bypass of Merka authorization.
- Implement Desktop Settings for external-provider credentials, fallback consent, request-token ceilings, monthly spend limits, and a service-owned usage ledger; validate cost reservation and failure behavior before enabling requests.
- Specify mobile execution, download/eviction behavior and remote inference authorization; embedding models remain a separate workload, not an assumed use of the text models.
