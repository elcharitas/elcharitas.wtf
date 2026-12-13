---
title: "Watching a balance is not recording a payment"
period: "2024-03"
drafted_at: "2026-12-13"
status: draft
category: engineering
read_time_in_minutes: 5
---

# Watching a balance is not recording a payment

An account balance can rise by three without any single payment of three having arrived. A script that watches the difference between balances cannot tell those histories apart.

In March 2024, I wrote a [Solana account watcher](https://github.com/elcharitas/solana-account-watch) that checked an account every half-second. When its balance increased, the script treated the difference as a deposit and attempted to transfer that amount elsewhere. The polling code was small:

```typescript
const updatedAccountInfo = await connection.getAccountInfo(
  accountPublicKey
);
const currentBalance = updatedAccountInfo?.lamports || 0;
```

The script observes a balance. A payment service needs an event with an identity, amount, destination, and outcome. Subtracting two balances cannot supply all of that information.

## What the subtraction actually tells us

An account rises from 10 units to 13 between observations. That could represent one incoming transfer, several transfers, or a larger incoming transfer combined with an outgoing one. The snapshots cannot distinguish those histories.

The difference records a net change. It does not identify the sender, distinguish separate transfers, or match a payment to an invoice.

The original log goes further than the evidence. It labels the watched account as “From,” although that address identifies the destination under observation. Here is the original increase-detection branch, including the outgoing transfer and baseline update:

```typescript
if (currentBalance > previousBalance) {
  const depositAmount = currentBalance - previousBalance;
  console.log(
    `Incoming deposit detected! From: ${accountAddress}, Amount: ${depositAmount} lamports`
  );

  // send the amount to another account
  const transaction = new Transaction().add(
    SystemProgram.transfer({
      fromPubkey: accountPublicKey,
      toPubkey: new PublicKey(process.env.HOLDER_ADDRESS || ""),
      lamports: depositAmount,
    })
  );
  const signature = await sendAndConfirmTransaction(
    connection,
    transaction,
    [accountKeypair]
  );
  console.log("Transaction sent with signature", signature);
}

previousBalance = currentBalance;
```

## Observation and action need separate records

The outgoing transfer runs inside the branch that detects an increase. If the process stops, its in-memory baseline disappears. If a transfer succeeds but its response never arrives, the next process needs durable evidence to decide whether another attempt is safe.

Preserve the identity of the incoming transaction and its relationship to an outgoing operation. If transaction A already produced sweep B, observing A again should return B’s recorded state rather than create another transfer.

Keep those identities separate. A sweep may combine several incoming movements, and a policy may exclude some movements from sweeping. Matching amounts cannot reliably reconstruct that relationship.

For example, record a pending sweep before submission. If the response is lost, restart by looking up that operation’s outcome. Retry only when its evidence and policy permit another attempt.

## The watcher changes the thing it watches

After the transfer attempt, the loop assigns its pre-transfer observation to `previousBalance`. The watcher has changed the account while retaining a baseline from before its own action.

To isolate the baseline issue, consider an illustrative sequence that leaves fees out of the arithmetic:

| Step | Account balance | Watcher's baseline |
| --- | ---: | ---: |
| Initial observation | 10 | 10 |
| Incoming movement of 3 | 13 | 10 |
| Watcher observes the increase | 13 | 10 |
| Sweep of 3 completes | 10 | 13 after the iteration |
| Another incoming movement of 1 arrives | 11 | 13 |

The next read sees 11 below 13, so the deposit branch does not run. The script then replaces its baseline with 11. It has missed the later incoming movement without an RPC failure.

Reading again after the sweep would reduce staleness but would not recover individual movements between observations. Faster polling narrows that interval; it does not turn snapshots into transaction history.

When the application cares about individual movements, transaction records should provide the primary evidence. A balance can then serve as a reconciliation check. The two sources answer different questions: the movement record explains why the balance changed, while the balance helps detect whether the application's recorded movements agree with the account's current state.

## Confirmation is part of the product contract

The connection uses `confirmed` commitment. Solana’s [balance RPC](https://solana.com/developers/docs/rpc/http/getbalance) accepts a commitment level because observations have different confirmation strengths.

The product can distinguish “detected” from “available.” Detection means it observed a relevant transaction; availability means the evidence meets its settlement policy. The backend should retain the reason a payment is waiting.

The same reasoning applies to transaction submission. “Submitted,” “confirmed,” and “recorded in our system” describe different boundaries. A successful RPC call does not establish that every later database write succeeded. A database record does not establish that an external transfer settled. Each statement should have its own evidence, even if the interface presents a compact summary.

## Polling needs an operational budget

The half-second sleep happens after the network calls and transfer work. The actual observation interval therefore includes their duration. Reducing the sleep increases request volume without fixing the event-identification problem.

The top-level catch logs an error and ends the program. A continuously running service must distinguish a quiet account from a stopped observer.

Track the last successful observation, the last durable position processed, and unresolved outgoing operations. A running process alone does not establish that it still observes the account successfully.

The useful checks cover two incoming movements between reads, an incoming movement during a sweep, restart after submission, and a lost submission response. These exercise the model’s assumptions rather than repeat its subtraction.

Before extending the script, choose its responsibility. An activity monitor needs observation status. An invoice matcher needs identity and attribution. A sweep service needs an operation record and a recovery policy. Each promise requires different evidence.
