---
title: "Money must survive the trip through your API"
period: "2025-11"
drafted_at: "2026-12-13"
status: draft
category: engineering
read_time_in_minutes: 5
---

An amount can be correct in a database and wrong on a payment confirmation screen. Precision can disappear during serialization, client parsing, or formatting, even when storage preserves every digit.

In November 2025, I worked on how numeric values travelled through payment-related interfaces. Understanding the stored type was only part of the job. The conversions between layers also determined what the user saw and what a later request submitted. The examples below use invented values and a simplified contract.

## An amount needs units as well as digits

Suppose an API returns `1250`. A caller cannot interpret that value without knowing whether it means 1,250 major currency units, 12.50 in a two-decimal currency, or a token quantity with another scale.

A currency identifier and an explicit representation make the value usable. A name such as `amountMinor` helps describe the representation, but the API still needs to define its currency and scale. Treating every amount as “cents” would silently import an assumption that does not apply to every currency.

For a product supporting one currency, that restriction can be explicit. A product supporting several currencies needs to retain the information required to interpret each amount.

## JSON transport can change an integer

JavaScript numbers have a finite safe integer range. MDN documents the largest safe integer as [2⁵³ − 1](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Global_Objects/Number/MAX_SAFE_INTEGER). Above that range, distinct integers can become indistinguishable after conversion to a number.

This example shows the loss and why converting the result back to text cannot repair it:

```typescript
Number("9007199254740993").toString();
// "9007199254740992"

BigInt("9007199254740993").toString();
// "9007199254740993"
```

Decimal arithmetic creates another issue. Values such as 0.1 and 0.2 do not have exact finite binary floating-point representations. Formatting a result to two decimal places may hide a visible difference, but that formatting decision does not provide an arithmetic model for the operation.

Integer minor units can suit a fixed-scale domain. An exact decimal type can suit work that requires decimal arithmetic at another scale. In either case, the transport and client code need to preserve the chosen representation.

For a two-decimal Nigerian naira (NGN) example, an API can carry minor-unit digits as a string:

```json
{
  "currency": "NGN",
  "amountMinor": "1250"
}
```

This represents 12.50 major units without asking the JSON parser to hold the minor-unit integer as a floating-point number. The currency stays attached while the receiving application validates and interprets the digits.

## A string still needs an accepted form

An empty string, a localized amount, scientific notation, and an integer are all strings. Changing a transport field to text preserves precision only if the receiving application knows which forms it accepts.

For non-negative integer minor units, one canonical form uses decimal digits without whitespace, grouping separators, or a plus sign. A signed balance and a strictly positive payment request need different acceptance rules even if both travel as strings.

This illustrative parser accepts that narrow non-negative form and returns an exact integer:

```typescript
function parseMinor(value: string): bigint {
  if (!/^(0|[1-9][0-9]*)$/.test(value)) {
    throw new Error("Expected canonical non-negative minor units");
  }
  return BigInt(value);
}

const amount = parseMinor("1250");
JSON.stringify({ currency: "NGN", amountMinor: amount.toString() });
```

The parser establishes a representation. The operation still defines whether zero is valid, which currency applies, and the maximum amount it accepts. An arbitrary-precision value can exceed a business limit or another system's capacity while remaining mathematically representable.

Keeping parsing at the input boundary also reduces accidental reinterpretation. A component sorting amount strings lexicographically can put “100” before “2.” A component coercing them to numbers can reintroduce precision loss. Display formatting, arithmetic, and ordering have different jobs.

## A missing amount is not zero

A malformed response, an amount beyond an operation limit, and an unavailable amount describe different situations. Replacing all three with zero makes the interface look stable while hiding the evidence a person needs to decide what happened.

A server accepting a payment request must validate the currency, representation, bounds, and business requirements again. Client validation can explain mistakes earlier, but a caller can modify or bypass the browser.

## Editable input is not yet an accepted amount

A person typing `12.` may be about to enter `12.50`. The form needs to retain unfinished text without treating it as either a completed amount or an immediate transaction error. An empty field should not quietly become zero.

When the user submits, the application can parse the decimal structure according to its allowed scale. Converting the text to floating point, multiplying, and rounding can discard the precision preserved elsewhere in the API.

Rounding also needs a defined purpose. The point at which it happens and the way split amounts reconcile to a total affect what the product accepts. Those decisions should follow the operation's requirements rather than a formatting helper's incidental defaults.

The useful verification follows values through the actual journey: storage, serialization, parsing, display, and submission. Zero, the smallest permitted unit, a large integer, an absent value, and excessive decimal places exercise different assumptions. A canonical parse-and-serialize round trip should preserve the value, while display text may intentionally differ. Following that distinction keeps readable output from becoming an accidental input contract.
