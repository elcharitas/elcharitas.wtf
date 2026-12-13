---
title: "What a state machine can actually guarantee"
period: "2026-11/2026-12"
drafted_at: "2026-12-13"
status: draft
category: engineering
read_time_in_minutes: 10
---

# What a state machine can actually guarantee

I started Continuant in late November 2026 to make business lifecycles and their requirements explicit in code. Its [public API](https://github.com/elcharitas/continuant/tree/52cfeec380b8edac33cf25c6f928f1a17bb956de) declares states, events, storage callbacks, and conditions around execution. The project raises a question that matters whenever a library promises stronger correctness: where does the guarantee stop, and what must the application still supply?

A state graph can reject an undeclared transition. It cannot, by that fact alone, make a database write atomic or undo an external request. Those operations cross boundaries the graph does not own. If the documentation leaves those boundaries implicit, an application can use the library exactly as shown and still assume a guarantee it never received.

This retrospective concerns the November and December design. The examples use generic approval and payment workflows. They explain the public library's boundaries without identifying private systems that motivated related engineering questions.

## Begin with the business lifecycle

A useful machine definition starts with the entity and the actions callers request. An approval record might move from pending to approved or rejected. A payment workflow might need states for a requested operation, uncertainty, and a known outcome. The states should represent facts that matter to the application, rather than names invented to make one handler easy to write.

This requires examining recovery before declaring the graph complete. If an external request times out, the business may not know whether the operation happened. Modelling that condition as ordinary failure can authorise a retry that repeats an accepted action. An uncertainty state preserves the distinction until evidence resolves it.

Continuant's historical design also uses state declaration order to constrain progression. That is a particular modelling choice, with implications for the lifecycles it can express. An application needs to represent revisiting work through appropriate explicit states and events rather than assuming the library accepts every graph shape.

The important point is that the machine should describe one coherent lifecycle. Selecting a different definition for each current state can scatter the business rules again. A caller should be able to find the allowed actions and outcomes in the same model that executes them.

Once the graph exists, each event still needs its actual requirements. Who may request it? Which facts must already hold? What persisted relationship must change? The graph provides structure for those questions; it does not answer them on behalf of the domain.

## The storage write has its own acceptance boundary

Consider two callers loading the same pending approval. Both can observe a valid source state. Both can pass authorization. If the storage writer blindly replaces the row, both may believe they performed the accepted transition. The earlier graph check does not prevent that race.

The [adoption guide](https://github.com/elcharitas/continuant/blob/52cfeec380b8edac33cf25c6f928f1a17bb956de/skills/continuant/references/adoption.md) therefore keeps a conditional source check in the storage writer. The application must provide conditional acceptance or an equivalent isolation mechanism. The library can validate the loaded and returned states, but the storage system decides which competing write actually becomes durable.

This is a useful distinction when reviewing code that appears repetitive. A source-state check before execution and a source-state condition in a database write may look similar, but they protect different boundaries. Removing the second because the first exists would discard the concurrency protection the application still owns.

The returned record matters too. A writer should return the actual accepted result, not a constructed object that merely resembles what it intended to store. Otherwise, a postcondition can inspect an optimistic description while the persisted data tells a different story.

For a generic versioned record, imagine both callers read version seven. The first writer accepts the transition only while version seven remains current and stores version eight. The second writer must then reject its stale version-seven attempt. Returning a newly constructed version-eight object from the second call would misrepresent storage acceptance, even if its state and identifier look correct. The library needs the writer's actual result to evaluate the lifecycle honestly.

I would verify this boundary with competing application requests and the real storage adapter. The meaningful outcome is that one accepted result survives and the stale attempt receives the defined response. A unit test that calls the transition function twice against an isolated object does not exercise the same storage race.

## A postcondition needs evidence

Postconditions can make requirements executable, but their usefulness depends on what they observe. A callback that returns `true` because the handler set `transferAllowed` has verified a decision flag. It has not established that the destination balance increased or that the source balance changed as required.

Continuant provides observation and requirement boundaries so an application can examine relevant facts before and after execution. The application must choose stable observations and meaningful predicates. A requirement about persisted relationships needs evidence from those relationships, rather than a value derived from the intended action.

For an illustrative transfer, the observation could include the accepted source and destination balances within the transaction's view. The postcondition can then relate the before and after values to the requested amount. That is a different statement from “the writer returned success.” It examines the domain result the operation promised.

The observation itself has assumptions. If another operation can change the observed data between reads without an appropriate isolation boundary, the predicate may not describe one coherent execution. A library cannot make arbitrary reads stable just because they occur inside named callbacks.

This is why I would describe guarantees together with their conditions. The engine orders and evaluates the declared requirements. The application supplies the observations, storage semantics, and predicates that give those requirements meaning. Both parts are necessary for the final claim.

## Failure does not imply rollback

Suppose a writer changes an in-memory map and a later postcondition fails. Throwing an error reports the failed requirement. It does not automatically restore the earlier map entry. The write has already happened unless the application provides a rollback mechanism.

The same issue appears with a database connection that commits each statement immediately. A library can await a callback and propagate its error, but it cannot undo a previously committed statement without an appropriate application-controlled transaction. The transaction boundary needs to include the writes and the checks whose failure must reject them.

This also affects audit records. If a business write succeeds but a required audit write fails, the application must decide whether both should roll back together. Placing the audit callback later in the lifecycle does not establish atomicity. The storage context has to implement the intended relationship.

Success notifications require similar precision. A successful machine lifecycle is not necessarily a committed database transaction. If the surrounding application commits afterward, work that depends on committed data must respect that later boundary. Calling an external notifier too early can publish a result the database eventually rejects.

I would therefore trace success outward through the application. The machine completes, the transaction commits, and any post-commit work becomes eligible. Each stage should have a clear owner. The name of a callback cannot substitute for evidence that the intended atomic boundary exists.

## A retry needs the identity of an intention

Repeated requests are normal in a distributed application. A browser retries, a worker restarts, or a caller loses a response. The application needs to distinguish the same logical command from a new command that happens to contain similar values.

An idempotency key identifies the logical request, while a fingerprint can bind that key to the command's meaning. If a caller reuses a key with different input, the application should follow its conflict policy rather than treating the changed command as the original completion. A key without that relationship can hide a different request behind an old result.

The completed result also matters. Returning the row's current state is not always equivalent to returning the original command's accepted outcome. Other operations may have changed the row since that completion. Durable command handling should preserve the result required by its retry contract.

Imagine an approval command completes, then a separate archival command changes the record again. A retry of the original approval should follow its defined completion contract. It should not accidentally execute approval against the archived record merely because the caller missed the earlier response. Preserving the original command identity and completion gives the application enough information to distinguish that retry from a new business action.

These records need an atomic relationship with the business write. If the domain change commits but the completed-command record does not, the next attempt may repeat work. If the application records completion first and the domain write fails, the retry may return success for an outcome that never became durable.

The library can define the information and execution protocol, but the storage adapter must preserve that relationship. Existing event or command records may already provide the necessary information. A callback contract does not automatically justify creating a new table when an appropriate durable record already exists.

## External effects require reconciliation

A database transaction cannot include an arbitrary external provider in its rollback boundary. If a provider accepts a request and the connection fails before the response arrives, the application has an uncertain outcome. Treating the timeout as proof of rejection would invent certainty that the transport did not provide.

Continuant's [public payment example](https://github.com/elcharitas/continuant/blob/52cfeec380b8edac33cf25c6f928f1a17bb956de/skills/continuant/examples/payment.ts) explores that case with a local provider fixture. The fixture preserves a receipt before losing the response. Recovery can then reconcile the original operation rather than creating another provider call. The example demonstrates the protocol against that fixture, not every real provider's behaviour.

A real integration needs the provider's documented idempotency and lookup semantics. It must preserve an operation identity, a validated request snapshot, ownership information, and the recorded outcome needed for recovery. The business machine can then interpret the reconciled result through an existing event.

The effect lifecycle and the business lifecycle have different jobs. One tracks the execution and recovery of external work. The other explains what that work means for the entity. Keeping them related without collapsing them helps the product say “payment outcome unknown” while the recovery process determines what actually happened.

Application tests should exercise those relationships. A provider accepts work and loses its response. The application restarts. Recovery finds the original result and updates the business record through the intended atomic boundary. That test protects an integration assumption a transition-graph test cannot establish.

## Make the boundary part of the promise

The value of a state-machine library is that it can make important requirements explicit and enforce them consistently within its execution boundary. That can remove duplicated handler logic and give reviewers a clearer model of the lifecycle. It also makes the remaining responsibilities easier to name.

I would assess an integration by examining those responsibilities directly: conditional writes, transaction ownership, meaningful observations, command identity, and provider reconciliation. Passing the library's own tests does not establish that an application's adapters satisfy those conditions.

The strongest guarantee is therefore a precise one. The engine enforces the declared lifecycle and requirements under the stated application conditions. The application supplies the durable and external boundaries that make those conditions true. Keeping that relationship visible is what makes the declaration useful as an engineering tool rather than merely a persuasive description of the code.
