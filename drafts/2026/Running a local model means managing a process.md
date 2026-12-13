---
title: "Running a local model means managing a process"
period: "2026-08"
drafted_at: "2026-12-13"
status: draft
category: engineering
read_time_in_minutes: 4
---

# Running a local model means managing a process

A model can finish downloading and still be unable to serve its first request. It needs a running process, enough memory, and evidence that startup completed.

I started [KiraLM](https://github.com/elcharitas/kiralm) in August 2026 as a local inference gateway. Its Rust CLI and daemon download GGUF models, manage `llama-server` processes, and expose API surfaces for existing clients.

The gateway must coordinate startup across callers, protect active requests from eviction, and explain when capacity prevents loading another model.

## Availability has several meanings

The supervisor declares the lifecycle explicitly:

```rust
pub enum LifecycleState {
    Unloaded,
    Loading,
    Ready,
    Draining,
    Failed,
}
```

Requests arriving during loading need a defined waiting or rejection policy. A process identifier alone does not establish readiness.

A startup failure and a later process exit also require different recovery. The downloaded file can remain intact while its runtime fails.

## Concurrent requests need one loading decision

Suppose two requests arrive for the same unloaded model. If each request independently decides to start a process, both can consume memory and compete for the same intended runtime. The fact that each handler checked “not loaded” does not make their combined behaviour correct.

The supervisor separates model-specific locks from an admission lock. One coordinates work on a model; the other coordinates models competing for shared capacity.

Two different models can each fit against the same initial budget while their combined demand does not. The second admission decision must observe the first reservation. Per-model locks alone cannot protect that relationship.

Startup failure must release or reconcile the reservation. A caller that stops waiting should not accidentally destroy shared startup work another caller needs.

## A request should hold a runtime lease

The supervisor exposes an engine lease and tracks active requests. The lease connects the runtime’s eviction eligibility to the work using it.

Hold that claim through the response body’s useful lifetime. Sending headers does not finish a token stream; releasing the lease early can permit eviction underneath it.

Verify this by keeping a stream open while requesting another model that requires eviction. The stream must retain its runtime claim. If no eligible model can free enough capacity, apply the defined waiting or rejection policy. Stream completion should then change eligibility.

## Memory admission is a policy with uncertainty

Admission compares loaded-model bytes and the incoming estimate against total memory minus headroom:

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

This is an estimate-based admission policy, not a bound on process memory. Context size, runtime allocations, and other processes still affect the machine.

With eight GiB total and two GiB reserved, the policy has a six-GiB model budget. Four GiB already assigned leaves two; a three-GiB model exceeds that by one. That arithmetic does not claim the operating system reports exactly two GiB available.

Headroom protects the workstation’s other work. Maximising residency while making the developer’s machine unusable would defeat the product’s purpose.

Explain whether rejection means the model cannot fit under the policy or that active work temporarily occupies capacity. Those conditions suggest different next steps.

## Eviction must respect work and intent

Recency ranks eviction candidates only after eligibility checks. KiraLM excludes active, hot, and non-ready models before sorting:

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

Draining separates stopping new work from finishing existing work. New requests should not acquire a runtime the supervisor has started removing.

Manual unload and automatic eviction should respect the same ownership rules. Otherwise, one control can interrupt work another path protects.

## Compatibility includes failure behaviour

Compatible endpoint names are only part of a client contract. Request fields, response structure, streaming, cancellation, and errors also determine whether the client works.

Map lifecycle outcomes accurately. A cold-model delay, memory rejection, and malformed request are different failures for a client that cannot inspect the local supervisor.

Bound automatic restarts and report exhaustion. The August supervisor has a restart policy so repeated child failures do not require an implicit retry loop in every caller.
