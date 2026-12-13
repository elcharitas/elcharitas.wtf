---
title: "What a state machine can actually guarantee"
period: "2026-11/2026-12"
drafted_at: "2026-12-13"
status: draft
category: engineering
read_time_in_minutes: 5
---

# What a state machine can actually guarantee

Two requests can both pass a state check and still compete to approve the same record. The graph describes a valid transition; storage decides which write takes effect.

I started [Continuant](https://github.com/elcharitas/continuant) in late November 2026 to declare business lifecycles and their requirements in code. The design needs a precise boundary between what the engine enforces and what the application supplies.

A graph can reject an undeclared transition. It cannot make an arbitrary database write atomic or undo an external request. Those guarantees require cooperation from storage and providers.

## Begin with the business lifecycle

Model states that matter to callers. An approval can be pending, approved, or rejected. An external payment also needs a representation for an uncertain outcome.

A timeout does not establish rejection. If the provider accepted the request, retrying as a new operation can repeat its effect. Keep uncertainty visible until evidence resolves it.

Continuant constrains progression through state declaration order. The application must choose explicit states and events that fit that model rather than assume every graph shape works.

## The storage write has its own acceptance boundary

Two callers can read the same pending record and both pass an earlier graph check. Storage still needs conditional acceptance to prevent competing writes from both reporting success.

The public approval example keeps that condition inside `save`:

```typescript
import { defineMachine } from "continuant";

const rows = new Map<string, { id: string; status: "pending" | "approved" }>();
rows.set("42", { id: "42", status: "pending" });

const reviews = defineMachine({
  name: "review",
  key: "id",
  state: "status",
  states: ["pending", "approved"],
  lock: ({ id }: { id: string }) => rows.get(id),
  authorize: ({ actor }) => {
    if (actor.id !== "reviewer") throw new Error("Not authorized");
  },
  save: ({ id, from, to }) => {
    if (rows.get(id)?.status !== from) return;
    const saved = { id, status: to };
    rows.set(id, saved);
    return saved;
  },
  events: { approve: { from: ["pending"], to: "approved" } },
});

const approved = await reviews.send({
  id: "42",
  event: "approve",
  actor: { id: "reviewer" },
});
```

The source check in the writer protects a different boundary from the graph check. A database adapter needs an equivalent conditional write or suitable isolation.

Return the actual accepted record. Constructing an object that resembles the intended result can make postconditions inspect a result the database never stored.

## A postcondition needs evidence

A callback that returns `true` because a handler set `transferAllowed` verifies a decision flag. It does not establish that the destination balance increased.

A transfer postcondition needs the relevant persisted balances before and after the write, observed within a coherent execution boundary.

If another operation can change those facts between reads without suitable isolation, the predicate may describe no single execution. Callback names cannot make unstable reads consistent.

## Failure does not imply rollback

If a writer changes a map and a later postcondition fails, throwing does not restore the map. Likewise, a library cannot undo a database statement that has already committed. The application’s transaction must cover the writes and checks that must succeed together.

The payment example owns that transaction boundary explicitly:

```typescript
async function transaction<Value>(db: Database, work: (tx: Database) => Promise<Value>) {
	db.exec("BEGIN IMMEDIATE");
	try {
		const value = await work(db);
		db.exec("COMMIT");
		return value;
	} catch (error) {
		db.exec("ROLLBACK");
		throw error;
	}
}
```

A successful machine lifecycle can still precede database commit. Schedule notifications that depend on durable data after the surrounding transaction commits. Required audit writes need the same atomic relationship as the business write.

## A retry needs the identity of an intention

An idempotency key identifies a logical command; its fingerprint binds the key to that command’s meaning. Reusing the key with different input needs a conflict policy.

Preserve the original accepted result. Returning the row’s current state can differ after another command changes it, and does not necessarily satisfy the original retry contract.

Store command completion atomically with the business write. Otherwise, the change can commit without its completion record, or completion can claim a change that failed.

## External effects require reconciliation

An external provider sits outside the database transaction. If it accepts a request and its response disappears, reconcile the original operation before deciding whether another call is safe.

The public payment example models that failure with a provider fixture that preserves its receipt and then loses the response:

```typescript
const receipts = new Map<string, EffectOutcome<string>>();
let chargeAttempts = 0;
const charges: PaymentInput[] = [];
const provider: Provider = {
	charge: async (input, key) => {
		chargeAttempts++;
		const existing = receipts.get(key);
		if (existing) return existing;
		charges.push(input);
		receipts.set(key, { status: "succeeded", value: "receipt-42" });
		throw new Error("Response lost after the provider accepted the payment");
	},
	find: async (key) => receipts.get(key) ?? { status: "absent" },
};
```

Recovery uses the same operation identity to find the recorded outcome. A real provider integration needs documented idempotency and lookup semantics; the fixture establishes only the protocol exercised by this example.

Keep the effect lifecycle distinct from the business lifecycle. The effect tracks execution ownership and recovery; the business state explains what the outcome means to the caller.

Check the integration across restart: accept provider work, lose its response, recreate the application, reconcile the original operation, and persist the business outcome. A graph test cannot verify those storage and provider relationships.

The engine enforces declared requirements within its execution boundary. Conditional storage writes, transactions, stable observations, and provider reconciliation make that guarantee applicable to the real system.
