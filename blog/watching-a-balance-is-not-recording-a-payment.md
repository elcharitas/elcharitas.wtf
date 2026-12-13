---
title: "Watching a balance is not recording a payment"
published_at: "2024-03-31"
status: published
category: engineering
read_time_in_minutes: 5
slug: watching-a-balance-is-not-recording-a-payment
---

An account balance can rise by three without any single payment of three having arrived. Two balance readings reveal the net change, not the transfers that produced it.

I’ve written a [Solana account watcher](https://github.com/elcharitas/solana-account-watch) that checks an account every half-second. When its balance increases, the script treats the difference as a deposit and attempts to transfer that amount elsewhere. This excerpt reads the current balance:

```typescript
const updatedAccountInfo = await connection.getAccountInfo(
  accountPublicKey
);
const currentBalance = updatedAccountInfo?.lamports || 0;
```

That is enough to observe a change. Matching an invoice or recording a payment needs more information, including a transaction identity, an amount, and a destination. The arithmetic cannot supply the missing identity.

## Several histories can produce the same balance

Suppose an account rises from 10 units to 13 between reads. One incoming transfer could explain it. So could several incoming transfers, or a larger incoming transfer combined with an outgoing one. The balance difference cannot distinguish those cases or establish which invoice should receive credit.

The watcher's log message makes another assumption. It prints the watched account after “From,” although that address identifies the account receiving observation, not evidence of the sender. The increase-detection branch shows both the message and the outgoing action:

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

An incorrect label matters even when the subtraction is right. A support view built from that log could identify a sender the script never established.

## An outgoing transfer changes the next observation

The script moves the detected amount from the watched account to a holding account. That operation is a sweep. After attempting it, the loop assigns the pre-transfer observation to `previousBalance`, retaining a baseline from before its own action.

Ignoring fees, the baseline changes as follows:

| Step | Account balance | Watcher's baseline |
| --- | ---: | ---: |
| Initial observation | 10 | 10 |
| Incoming movement of 3 | 13 | 10 |
| Watcher observes the increase | 13 | 10 |
| Sweep of 3 completes | 10 | 13 after the iteration |
| Another incoming movement of 1 arrives | 11 | 13 |

The next read sees 11 below 13, so the deposit branch does not run. The script replaces its baseline with 11 and has missed the later incoming movement without an RPC failure.

Reading again after the sweep would reduce staleness. It would not recover individual transfers that happened between observations. Faster polling narrows that interval without turning account snapshots into transaction history.

For an application that needs individual movements, transaction records provide the primary evidence. A balance can then help reconcile the application's recorded movements with the account's current state. These sources have complementary jobs: one explains changes, while the other helps check their combined result.

## A restart needs records that outlive the process

The watcher's baseline exists only in memory. When the process stops, it loses the information used to interpret the next balance. Submission adds another uncertainty: an outgoing transfer may succeed while its response never reaches the caller.

A more durable sweep service needs to preserve the relationship between incoming evidence and an outgoing operation. If transaction A already produced sweep B, seeing A again should find B's recorded state instead of creating another transfer.

Those identities remain separate because a sweep may combine several incoming movements, while a policy may exclude others. Matching amounts later cannot reliably reconstruct which movements authorised a particular outgoing action.

A pending-operation record also gives recovery a starting point. After a lost response, the restarted service can look up the original operation's outcome and decide whether its policy permits another attempt. Without that record, retrying can depend on a guess about what happened before the process stopped.

## Detection and availability need different evidence

The watcher's RPC connection uses `confirmed` commitment. Solana's [balance RPC](https://solana.com/developers/docs/rpc/http/getbalance) accepts a commitment level because observations can have different confirmation strengths.

A product built around account observation can distinguish “detected” from “available.” Detection means it observed a relevant transaction. Availability means the transaction meets the product's settlement policy. Its backend needs to retain the reason a payment remains waiting, even if the interface keeps those labels short.

Submission, confirmation, and recording in the application database also remain separate events. A successful RPC call does not establish that a subsequent database write succeeded. A database row does not establish that an external transfer settled. Each statement needs evidence from the operation it describes.

## Quiet activity and stopped observation look alike without monitoring

The half-second sleep occurs after network calls and transfer work, so their duration contributes to the actual observation interval. Reducing the sleep increases request volume without repairing the missing transaction identity.

The watcher's error handler logs a failure and ends the program. For a continuously running observer, silence can therefore mean either no activity or no observation. The last successful read, last durably recorded transaction, and unresolved outgoing operations help distinguish those conditions.

The valuable verification cases follow these failure modes: multiple incoming transfers between reads, an incoming transfer during a sweep, restart after submission, and a lost submission response. They examine what the service can know. Repeating the subtraction in a test would not address the assumptions that make the result meaningful.
