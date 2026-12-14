# Exact binary identity on model-worker RPCs

The browser bundle is bound to the actual WASM SHA-256 recorded after wasm-pack
by `scripts/record-wasm-build.mjs`. The worker hashes fetched binary bytes before
initialization, then checks the native Project schema/protocol fingerprint.
Every request and response carries schema, protocol revision, Project contract
fingerprint and binary SHA. The main thread rejects mismatched responses before
accepting any result and rejects all pending calls from that worker. The worker
rejects a mismatched caller before native model parsing. Saved models stay intact.

Evidence on actual module 252a2a2c154be8d8102e3cdfe42e8fd612d2dc17a40810b72fc94d296430dfbd:

- Four focused unit checks pass for protocol and implementation-only mismatch.
- `a19-worker-identity-browser.log`: 3/3 actual browser flows pass, including a real
  native edit, rejection of legacy/same-schema stale worker replies with exact
  stored-model preservation, and rejection of a stale caller by the real worker.
- `a19-worker-identity-build.log`: production component/contract/type/build gates pass.

The generated binary manifest is in the ignored `web/pkg` build directory; it is
recreated with every actual module build. No fake hash or broad schema wildcard
is used to accept a cached engine.
