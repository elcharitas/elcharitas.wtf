---
title: "Watching a balance is not recording a payment"
period: "2024-03"
drafted_at: "2026-12-13"
status: draft
category: engineering
read_time_in_minutes: 10
---

# Watching a balance is not recording a payment

In March 2024, I wrote a small Solana account watcher. It fetched an account, remembered its balance, and checked again every half-second. When the balance increased, it treated the difference as a deposit and attempted to transfer that amount to another account. The [original implementation](https://github.com/elcharitas/solana-account-watch/blob/63f638a0ed534d2280e942d5dec1b2a3625fa01b/index.ts) fits comfortably on one screen.

That small program provides a useful starting point for a larger engineering question: what evidence does a system need before it can say that a payment happened? A balance is an observation of an account at a point in time. A payment is an event with an identity, an amount, a destination, and an outcome. Moving between those two descriptions requires decisions that the subtraction alone cannot make.

This is a retrospective on that prototype. The more durable design discussed here is an extension of its problem, rather than a claim that the original script implemented a payment service. Keeping that distinction clear makes the example more useful. We can examine exactly what the script knows, where its assumptions stop, and what another application would need before using similar logic to credit a customer.

## What the subtraction actually tells us

Suppose an account has a balance of 10 units when the first observation arrives and 13 units when the next one arrives. The difference is three. It is tempting to label that difference an incoming payment of three units, but several histories could produce the same pair of observations. One transfer might have arrived. Several transfers might have arrived. A larger incoming transfer and an outgoing transfer might have happened between the reads.

The balance difference cannot recover those histories. It tells us the net change between observations. It does not identify a sender, a transaction, or the number of movements. This matters immediately if a product needs to associate a payment with an invoice. Even a correct net amount does not establish which customer paid it or whether the application should settle two invoices.

The original log message also illustrates how easily a label can outrun the available evidence. It prints the watched account address after the word “From.” That identifies the observed account, without establishing the sender. The arithmetic can be correct while the explanation is wrong. A support interface built on that message could therefore create more certainty than the underlying data supports.

For an account activity indicator, a balance increase may be enough. For an accounting record, it is insufficient. The required evidence depends on the promise the product makes. Before choosing the polling interval, I would define that promise: show recent activity, sweep available funds, match invoices, or maintain a customer balance. Those are different jobs, even when they begin with the same RPC client.

## Observation and action need separate records

The prototype performs an outgoing transfer inside the branch that detects an increase. That makes the flow easy to follow, but it also joins two independent facts: an observation arrived, and a new financial action should occur. If the process stops between those steps, memory alone cannot explain what happened. If the network accepts a transfer but its response never reaches the caller, that caller may not know whether retrying would repeat the action.

A more durable design would first preserve the observation or transaction identity. It would then decide whether that evidence authorises a transfer. Finally, it would record the outgoing operation and its outcome. These records need not require a complicated event platform. A small database with explicit uniqueness and state rules can provide a much stronger basis than a variable called `previousBalance`.

The important property is that the same evidence has the same identity after a restart. If transaction A has already produced sweep operation B, seeing A again should return B's recorded state. It should not create a fresh transfer because the process has forgotten its last loop iteration. That is the practical purpose of an idempotency boundary: repeated delivery of the same logical instruction should not create additional business effects.

There are two identities to preserve here. The incoming evidence has an identity, and the outgoing operation has another. Treating them as interchangeable makes reconciliation harder. A single sweep may combine several incoming movements. A policy may exclude another movement from sweeping. Store that relationship deliberately; matching amounts cannot establish it later.

Consider an illustrative sequence. The watcher records an incoming transaction, creates a pending sweep, submits it, and then loses its connection. On restart, the pending operation is still present. The next step is to look up its outcome using the information already recorded. A new transfer should only follow when the application has evidence that the original operation did not complete and that its policy permits another attempt.

## The watcher changes the thing it watches

There is another subtle issue in the original loop. After attempting the outgoing transfer, it assigns the previously observed balance to `previousBalance`. That value describes the account before the outgoing action. The watcher has changed the account while retaining a baseline from before its own change.

Imagine the account rises from 10 to 13, and the watcher attempts to send three units elsewhere. If another incoming movement happens before the next observation, the net balance may still be below 13. Comparing the new balance with that old baseline would not isolate the later incoming movement. Whether the transfer succeeded, which account paid its fee, and what happened between reads all affect the result.

To isolate the baseline issue, consider an illustrative sequence that leaves fees out of the arithmetic:

| Step | Account balance | Watcher's baseline |
| --- | ---: | ---: |
| Initial observation | 10 | 10 |
| Incoming movement of 3 | 13 | 10 |
| Watcher observes the increase | 13 | 10 |
| Sweep of 3 completes | 10 | 13 after the iteration |
| Another incoming movement of 1 arrives | 11 | 13 |

At the next read, 11 is below 13, so the incoming-deposit branch does not run. The script then replaces its baseline with 11. The later incoming movement has disappeared from this detection method, even though every individual subtraction followed the code correctly. This is a consequence of the model, without requiring an RPC failure or an unusually slow network.

Reading the balance again after the transfer would make the local model less stale, but it would not solve the event-identification problem. There would still be an interval between observations. More frequent polling narrows that interval; it does not make the balance difference a transaction history. This is an example of improving the accuracy of the wrong abstraction.

When the application cares about individual movements, transaction records should provide the primary evidence. A balance can then serve as a reconciliation check. The two sources answer different questions: the movement record explains why the balance changed, while the balance helps detect whether the application's recorded movements agree with the account's current state.

That approach also changes failure handling. A missed notification becomes a recoverable gap in a transaction sequence. A restarted process can resume from a durable position and reconcile what it missed. With only two balance snapshots, the missing information may be impossible to reconstruct from the snapshots themselves.

## Confirmation is part of the product contract

The script creates its connection with a `confirmed` commitment. That is an explicit choice about the evidence it accepts from the network. Solana's [balance RPC documentation](https://solana.com/developers/docs/rpc/http/getbalance) exposes commitment as an option because an observation's confirmation level matters. An application should make the same choice deliberately when deciding what to tell a customer.

An interface can distinguish “detected” from “available.” The first can mean that the application has observed a relevant transaction. The second can mean that the evidence meets the application's settlement policy. If those labels collapse into one success message, later changes become confusing. The customer sees a completed payment while the backend is still deciding whether it can rely on the evidence.

This does not require displaying network terminology throughout the interface. Most customers need an accurate next step and an understandable status. The backend, however, should retain enough detail to explain why a payment is waiting. A generic loading indicator cannot replace a state that the application can inspect and recover.

The same reasoning applies to transaction submission. “Submitted,” “confirmed,” and “recorded in our system” describe different boundaries. A successful RPC call does not establish that every later database write succeeded. A database record does not establish that an external transfer settled. Each statement should have its own evidence, even if the interface presents a compact summary.

For a small prototype, it is reasonable to stop at observing and logging. The mistake would be describing that prototype as if it already provided all these guarantees. Scope is an engineering tool. A clearly limited watcher is easier to improve than a short script carrying the unstated responsibilities of a payment processor.

## Polling needs an operational budget

The half-second delay looks like a request every half-second, but the loop waits for network calls before sleeping. Its actual interval includes the request and any transfer work. A slow response therefore changes the observation schedule. If the watcher monitors several accounts, the design also needs a decision about concurrency and provider limits.

I would define a budget for observation latency, request volume, and recovery time before reducing the delay. A dashboard that tolerates several seconds of delay has different requirements from an operation that must react quickly. Polling faster without a stated requirement can increase cost and failure pressure while leaving correctness unchanged.

Failure should also produce information beyond a single terminal log. The original top-level catch prints an error and ends the program. That is a reasonable prototype boundary, but a continuously running watcher needs an operator-visible distinction between quiet activity and stopped observation. Otherwise, the absence of a message could mean either that nothing happened or that the watcher is no longer running.

Useful operational signals would include the last successful observation time, the last durable position processed, and unresolved outgoing operations. Those signals support recovery decisions. Counting log lines or reporting that the process exists does not establish that it is still observing the right account successfully.

Testing should follow the same boundaries. The valuable cases are not just “13 minus 10 equals three.” They include two incoming movements between observations, a restart after submission, a lost submission response, and an incoming movement during a sweep. Each case examines a different assumption in the design rather than repeating the arithmetic.

## The useful limit of a small script

The account watcher is useful because its assumptions are visible. It offers an inexpensive way to explore account observation and outgoing transfers without hiding the flow behind a large framework. Reading it now, I can point to the exact moment an observation becomes a decision and the exact variable that disappears when the process stops.

If I extended it, I would first choose one responsibility and give that responsibility durable evidence. An activity monitor needs honest observation status. An invoice matcher needs transaction identity and attribution. A sweep service needs an operation record and a recovery policy. Combining those responsibilities can come later, after their individual contracts are clear.

That is the engineering value I take from this project. A short program can demonstrate an idea, but the product's promise determines the records it must preserve. Once the application promises that an account received money or that a transfer completed, a changing number is only the beginning of the evidence.
