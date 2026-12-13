---
title: "Running a local model means managing a process"
period: "2026-08"
drafted_at: "2026-12-13"
status: draft
category: engineering
read_time_in_minutes: 10
---

# Running a local model means managing a process

I started KiraLM in August 2026 as a local inference gateway. Its [historical README](https://github.com/elcharitas/kiralm/blob/1cbb27511c3c61d64513e8c9373e1c0cb0d2fc68/README.md) describes a Rust binary that acts as both CLI and daemon, downloads GGUF models, manages `llama-server` child processes, and exposes compatible API surfaces. That description contains several systems problems before the first generated token appears.

A model file on disk is not a running model. A running process is not necessarily ready to accept a request. A ready process may be busy, too expensive to keep resident, or about to exit. If the product presents all those conditions as a single “loaded” flag, the implementation has to reconstruct the missing distinctions whenever something goes wrong.

This retrospective focuses on the August implementation, particularly its supervisor and residency code. It does not claim complete compatibility with every client or a measured performance advantage. The engineering question is how a local application can make process state, memory decisions, and request ownership understandable enough to manage reliably.

## Availability has several meanings

A user may say that a model is available because its download completed. The gateway may say it is available because a child process exists. A client may mean that a request can begin immediately. Those are different states, and the product should avoid letting one word conceal the distinction.

The historical [supervisor](https://github.com/elcharitas/kiralm/blob/1cbb27511c3c61d64513e8c9373e1c0cb0d2fc68/src/engine/supervisor.rs) uses an explicit lifecycle including unloaded, loading, ready, draining, and failed states. The transitions matter because they describe which operations are valid at a particular point. An unloaded model must load before it can become ready. A ready model can drain before it becomes unloaded.

That structure creates a place to explain waiting. A request that arrives during loading can share the loading operation or receive a defined response. It should not need to guess whether a process identifier means that inference is ready. The supervisor owns that interpretation.

Failure also becomes more specific. A process can fail during startup or after it has served requests. A downloaded model can remain on disk while its runtime fails. Keeping those facts separate lets the interface offer a useful next action, such as retrying startup, inspecting an error, or selecting another model.

This is a product benefit as much as an implementation benefit. A local application should be able to tell its user what it is doing and why a request has not begun. A spinner without a lifecycle leaves the user to diagnose whether they are waiting for a download, a process, or a response.

## Concurrent requests need one loading decision

Suppose two requests arrive for the same unloaded model. If each request independently decides to start a process, both can consume memory and compete for the same intended runtime. The fact that each handler checked “not loaded” does not make their combined behaviour correct.

The historical supervisor has model-specific locks and a separate admission lock. These are useful boundaries to examine. Coordination for one model prevents duplicate lifecycle work on that model. Coordination for admission addresses a different problem: several models competing for a shared resource budget.

Those responsibilities should remain distinct. Serializing every request behind one global lock would simplify some reasoning but could unnecessarily block unrelated work. Using only per-model coordination would leave a race when two different models each conclude that the same remaining capacity is available.

I would review the locking design by following the decisions it protects. Which code decides that a process must start? Which code reserves capacity? Which code publishes the ready runtime? A lock is useful when its protected invariant is clear, rather than merely because it surrounds a large block of asynchronous work.

For example, two different models might each fit if considered against the same initial budget, while their combined demand does not. Per-model locks allow both loading decisions to proceed because the identifiers differ. The admission decision therefore needs coordination across models. After the first decision reserves capacity, the second must observe that reservation before accepting more work. This case explains the purpose of the admission boundary more clearly than describing the supervisor as generally “thread safe.”

The same review needs failure paths. If startup fails after admission, the reserved capacity and lifecycle state must reach a consistent result. If a caller stops waiting, that should not automatically destroy shared startup work another caller needs. Cancellation policy belongs to the supervisor's contract, not to accidental ownership of the first request future.

## A request should hold a runtime lease

A model that appears idle can become busy between a status check and an eviction decision. The gateway therefore needs more than a timestamp to know whether it can unload a process. It needs a relationship between active requests and the runtime they are using.

KiraLM's supervisor exposes an engine lease and tracks active requests. The lease gives a request a concrete ownership relationship with the selected runtime. Releasing it updates activity information. That is a useful shape because it connects eligibility for eviction to the actual lifetime of work, rather than to a separate convention every caller must remember.

The details matter for streaming. A request is not finished merely because response headers were sent. While the process produces tokens, the runtime remains in use. The lease should therefore cover the work that depends on the child process, including the relevant response-body lifetime.

I would verify that boundary with cancellation and early-error cases as well as successful completions. A disconnected client should eventually release the activity claim. A failed upstream request should not leave the model permanently busy. A response stream should not release its claim so early that another operation can evict the process underneath it.

A useful fixture would hold one response stream open, request another model that would require eviction, and inspect the accepted outcome. The existing stream should retain its runtime claim. If no other eligible model can free enough capacity, the admission request should follow the defined rejection or waiting policy. Completing the stream should then change eligibility. This tests the relationship between request lifetime and resource policy, rather than merely checking that an activity counter increments.

These are integration requirements, not automatic consequences of defining a lease type. The type provides a useful mechanism. The application still has to retain it for the correct lifetime and ensure that every request path participates in the same contract.

## Memory admission is a policy with uncertainty

The historical [residency module](https://github.com/elcharitas/kiralm/blob/1cbb27511c3c61d64513e8c9373e1c0cb0d2fc68/src/residency.rs) checks whether currently loaded bytes plus the incoming model fit within total memory minus configured headroom. It also defines an eviction order for models that are ready, not marked hot, and have no active requests. Those are explicit policy choices.

It is important to describe that admission check accurately. It is not a guarantee that a process can never exceed its memory estimate. Runtime allocations, context sizes, and other processes still affect the machine. The check is an admission policy based on the quantities supplied to it.

For an illustrative budget, take eight GiB of total memory and reserve two GiB of headroom. Four GiB already assigned to loaded models leaves two GiB under this policy. A new model estimated at three GiB exceeds the remaining budget by one GiB. That arithmetic can explain an admission rejection. It cannot establish that the operating system will report precisely two GiB as available, because the policy and the live machine measurement describe different things.

Headroom expresses a further product decision: the gateway should leave capacity for the operating system and other work. Local inference often runs on a workstation that its owner still needs for development. Maximising model residency at the expense of the rest of the workstation may produce a technically busy but practically unusable product.

I would expose enough information to explain a rejection. The user should know whether a model cannot fit under the configured policy or whether capacity is temporarily occupied by active work. Those conditions suggest different actions. One may require a smaller model or a changed configuration; the other may require waiting.

Measurements also need honest labels. The historical code distinguishes memory readings used for display from the admission calculation. That distinction keeps a displayed estimate separate from the exact value governing acceptance. A useful interface should retain that distinction instead of presenting every memory number as interchangeable certainty.

## Eviction must respect work and intent

Least-recently-used eviction is an understandable starting point, but recency alone is not enough. A recently quiet model may be deliberately kept hot. An older model may still have an active request. A loading or failed process may require a lifecycle action rather than ordinary eviction.

The historical eligibility filter makes those distinctions explicit before sorting candidates by last use. That ordering is useful: first identify eligible candidates, then decide which candidate to choose. Combining policy and ranking into one score can make it harder to explain why the supervisor removed a particular process.

Draining provides another boundary. Before stopping a ready runtime, the supervisor needs a policy for incoming and existing work. Existing requests may need to finish, while new requests should avoid acquiring a runtime that the supervisor has started removing. The lifecycle should reflect that interval rather than jumping directly from ready to absent.

I would make a user-requested unload follow the same ownership rules as automatic eviction. Otherwise, the product can protect active requests during memory pressure while interrupting them through a manual control. Different entry points should not accidentally create different definitions of safe process removal.

The interface can remain simple. The interface can show that a request uses a model, that the supervisor is releasing it, or that the budget prevents loading it. The complexity belongs in a supervisor that can explain those states. Hiding the states does not remove the work required to manage them.

## Compatibility includes failure behaviour

An OpenAI- or Anthropic-compatible surface is useful because existing clients may already know how to call it. But a familiar endpoint path is only part of compatibility. Request fields, response structure, streaming events, cancellation, and error behaviour also affect whether a client can use the gateway correctly.

I would establish compatibility through explicit supported operations and client-level checks. A client should be able to send the supported request, consume the resulting stream or response, and interpret a failure without relying on undocumented exceptions. Unsupported features should produce a clear result rather than being silently ignored.

The process lifecycle influences that contract. A cold model may introduce startup delay. A failed model may require a retry policy. A memory rejection should not masquerade as a malformed prompt. Mapping those conditions into the API is part of making the gateway useful to software that cannot inspect the local supervisor directly.

Automatic restarts need an equally clear limit. A child process that repeatedly fails should not trigger an endless sequence of expensive restarts. The historical supervisor includes a restart policy, which gives that behaviour an explicit place to live. The application still needs to report when the policy has stopped trying.

The useful local-AI product is therefore more than a wrapper around inference. It manages a file, a process, a shared resource budget, and the requests depending on them. KiraLM made those relationships concrete. The direction I would keep is to make every transition observable and every ownership boundary explicit before promising that another request can safely begin.
