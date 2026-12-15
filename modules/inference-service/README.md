# Inference Service

An isolated Bun process planned for local GGUF inference using `node-llama-cpp`. The main daemon will own lifecycle supervision and authorized fallback routing. Bun hosts the service; native llama.cpp executes the model.

The initial process exposes only the shared `/health` response on `127.0.0.1:13339`; model loading and the OpenAI-compatible inference API are intentionally deferred until their requirements are defined.

The proposed [local model management design](../../docs/architecture/local-model-management.md) defines Simple and Advanced starter candidates, hardware-aware selection and verified offline acquisition. It also considers MLX on Apple Silicon and vLLM as future alternatives; both require separate runtime packaging and an explicit decision about additional processes. These capabilities are not implemented.
