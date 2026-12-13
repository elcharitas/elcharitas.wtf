---
title: "Running a local model means managing a process"
published_at: "2026-08-31"
status: published
category: engineering
read_time_in_minutes: 5
slug: running-a-local-model-means-managing-a-process
---

A local language model can finish downloading and still be unable to serve its first request. The file needs a process that can load it, enough memory for that process, and a readiness check before requests begin.

I’m building [KiraLM](https://github.com/elcharitas/kiralm) as a local inference gateway. Its Rust CLI and daemon download GGUF model files, manage `llama-server` processes, and expose OpenAI- and Anthropic-compatible HTTP endpoints. Managing those processes is a substantial part of making the interface useful.

## Downloaded, loading, and ready are different conditions

KiraLM uses a process supervisor to track each model's runtime. That supervisor records whether a model is unloaded, starting, ready, shutting down, or failed:

```rust
pub enum LifecycleState {
    Unloaded,
    Loading,
    Ready,
    Draining,
    Failed,
}
```

A request arriving during `Loading` cannot assume that a process identifier means inference is ready. It needs a defined response: wait for startup, share work already underway, or receive a clear rejection.

Failure also needs a specific meaning. A process that fails during startup has never been ready. A process that exits after serving requests interrupts an existing runtime. In either case, the downloaded model file may remain intact, so downloading it again is not automatically the right recovery.

These distinctions let the interface explain what a user is waiting for instead of displaying the same loading indicator for every delay.

## Two startup decisions can compete for one budget

Two requests for the same unloaded model can both decide to start it if they check independently. A per-model lock coordinates that startup work so the requests do not each act on the same earlier observation.

Different models create another problem. Two model estimates might each fit against the same initial memory budget while their combined demand does not. Coordinating requests only by model identifier leaves those decisions unrelated.

KiraLM therefore separates model-specific locks from an admission lock. The admission lock coordinates decisions about the memory capacity shared across models. A later startup decision must account for capacity already committed to earlier work.

Failure handling belongs to this coordination too. If startup fails, the recorded runtime and capacity accounting need to reflect that failure. A request that stops waiting should not accidentally cancel startup work another request still needs.

## A request needs to retain its use of a model

A timestamp cannot establish that a model is idle. A request may begin after the supervisor inspects an activity timestamp but before it completes an eviction decision.

KiraLM represents a request's use of a runtime through an engine lease. The supervisor tracks active uses, and releasing a lease updates that activity information. This connects eviction eligibility to work that actually depends on the process.

For streaming responses, the lease needs to cover the response body's useful lifetime. Sending HTTP headers does not finish token generation. Releasing the lease at that point could make the model appear idle while the client still consumes its output.

A useful check holds a stream open while another model requests enough memory to require eviction. The existing stream should retain its runtime claim. If no other model is eligible for removal, the new request must follow the defined waiting or rejection policy. Finishing the stream should then change eligibility.

## A memory estimate supports a policy, not a physical limit

Before starting another model, KiraLM compares its estimate plus loaded-model bytes against a budget that excludes memory reserved for the rest of the workstation:

```rust
pub fn check_admission(
    currently_loaded_bytes: u64,
    new_model_bytes: u64,
    total_ram_bytes: u64,
    headroom_bytes: u64,
) -> Result<(), u64> {
    let budget = total_ram_bytes.saturating_sub(headroom_bytes);
    let needed = currently_loaded_bytes + new_model_bytes;
    if needed <= budget {
        Ok(())
    } else {
        Err(needed - budget)
    }
}
```

The reserved amount is headroom for the operating system and other applications. With eight GiB total and two GiB reserved, the model budget is six GiB. Four GiB already assigned leaves two; a three-GiB estimate exceeds that by one.

That calculation explains an admission decision. It does not establish that the operating system reports exactly two GiB available, or that the new process can never exceed its estimate. Context size, runtime allocations, and other processes still affect actual memory use.

The user also needs to understand why loading failed. A model that cannot fit under the configured policy presents a different choice from one temporarily blocked by active work. The first may require a smaller model; the second may require waiting.

## Eviction begins with eligibility

Least-recently-used eviction orders candidates by when they last served work. Before applying that order, KiraLM excludes models with active requests, models marked to remain loaded through the `hot` flag, and models that are not ready:

```rust
pub fn lru_eviction_order(
    candidates: impl IntoIterator<Item = ResidencyCandidate>,
) -> Vec<ResidencyCandidate> {
    let mut eligible: Vec<_> = candidates
        .into_iter()
        .filter(|item| item.ready && !item.hot && item.active_requests == 0)
        .collect();
    eligible.sort_by(|left, right| {
        left.last_used
            .cmp(&right.last_used)
            .then_with(|| left.canonical_id.cmp(&right.canonical_id))
    });
    eligible
}
```

The supervisor first determines which processes it may remove, then ranks those candidates by recency. An old model with an active request is not interchangeable with an old idle model.

Shutdown also takes time. A draining state can stop new work while existing requests finish, rather than making a runtime appear absent as soon as removal begins. Manual unload and automatic eviction need consistent rules about this ownership.

## Client compatibility includes waiting and failure

Familiar endpoint names help existing clients connect, but streaming, cancellation, response structure, and errors determine whether those clients can actually work. A cold-model delay, a memory rejection, and an invalid request need different explanations.

Repeated child-process failures need a limit as well. KiraLM's supervisor has a restart policy so retry decisions have one owner instead of becoming an implicit loop in every caller.

The local inference interface depends on these relationships between files, processes, memory, and requests. Generating tokens is only useful once the gateway can explain which runtime owns the work and what happens when that runtime cannot continue.
