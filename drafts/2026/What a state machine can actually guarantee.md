---
title: "What a state machine can actually guarantee"
period: "2026-11/2026-12"
drafted_at: "2026-12-13"
status: draft
category: engineering
read_time_in_minutes: 6
---

Two requests can read an approval record as pending before either saves a change. Both can then try to approve it. A rule that permits approval from the pending status does not, by itself, decide which request gets to perform the write.

An approval record has a status, such as pending, approved, or rejected. A state machine describes which changes between those statuses are allowed and runs the checks associated with each action. I started [Continuant](https://github.com/elcharitas/continuant) in late November 2026 to put these rules in one place. Making the rules explicit also meant explaining where the library needs help from application storage and external services.

## Approval rules and competing writes

In this example from Continuant, `rows` holds approval records in memory. The `approve` event permits a change from `pending` to `approved`, while `authorize` restricts the action to a reviewer. The `save` callback performs the write:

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

The condition inside `save` matters. An earlier read may have found a pending record, but that observation can become stale before a write. The callback checks the current status again and returns without writing if it no longer matches the expected source status, `from`.

This example uses a synchronous in-memory map. A database-backed application needs equivalent protection at its own write boundary, through a conditional update or suitable transaction isolation. Checking a status before issuing an unconditional database update would leave time for another request to change the record.

The callback must also return the record it actually stored. Returning a newly constructed object after storage rejected the update would tell Continuant that a transition succeeded when it did not.

## A successful callback is not proof of the business result

A postcondition is a check of what must hold after an action. Its value depends on what it examines. If a transfer handler returns `transferAllowed: true`, checking that flag proves only that the handler reported permission. It does not prove that money moved between accounts.

A check of the transfer itself needs the source and destination balances before and after the write. It can then establish whether the source decreased and the destination increased by the requested amount. Those observations must belong to a coherent transaction; unrelated reads taken while other transfers run may not describe one operation.

Continuant can order and evaluate the declared checks. The application supplies the stored facts those checks examine. A stronger predicate cannot compensate for observations that do not establish the claimed result.

## A failed check needs somewhere to roll back

Suppose a callback changes an in-memory map and a later check throws. The exception reports failure, but it does not restore the map. The same applies to a database statement that has already committed.

The project's payment example gives the application an explicit transaction wrapper around a Bun SQLite connection:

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

Writes and checks inside `work` share this transaction. A failure reaches the catch block, which rolls back instead of committing. The wrapper belongs to the application because the application owns the database connection and transaction policy.

This distinction also affects notifications and audit records. A required audit write needs an atomic relationship with the business write. A notification that announces committed data must wait for the surrounding transaction to commit. Completion of a library callback is not automatically completion of that transaction.

## A repeated request needs its original result

A caller can lose a response after an action succeeds. To recognise a retry, the application needs a stable command identifier, often called an idempotency key. A fingerprint of the command's input ties that identifier to what the caller originally requested.

Reusing the identifier with different input must not silently return an unrelated completion. Reusing it with the same input should follow the original command's completion policy. That may require preserving its accepted result rather than returning a record another action has since changed.

The command's completion record and business write need to commit together. Otherwise, a successful write can remain unrecorded as a completed command, leaving a retry free to repeat it.

## A payment timeout leaves an unanswered question

An external payment provider cannot join an ordinary application database transaction. If it accepts a charge and its response disappears, rolling back local data does not undo the charge.

Continuant's payment example reproduces that situation with a local provider fixture. The fixture stores a receipt before throwing an error to simulate a lost response:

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

A later lookup through `find` can retrieve the receipt using the same operation key. Recovery therefore investigates the original charge instead of immediately issuing a new one. A real integration needs a provider with documented support for the idempotency and lookup behaviour it relies on.

The order and provider operation also need different records. An order status explains the outcome to the customer, including when payment remains uncertain. An operation record tracks the attempt and the information needed to recover it. One does not replace the other.

This is the useful limit of a state-machine library's guarantee. Continuant can enforce declared transitions and checks. Conditional database writes, transactions, meaningful observations, and provider reconciliation connect those rules to what the application actually stores and does.
