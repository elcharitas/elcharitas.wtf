---
title: "Money must survive the trip through your API"
period: "2025-11"
drafted_at: "2026-12-13"
status: draft
category: engineering
read_time_in_minutes: 4
---

# Money must survive the trip through your API

The amount in your database can be correct while the number on the confirmation screen is wrong. Precision can disappear during serialization, client parsing, or formatting.

In November 2025, I worked on how numeric values travelled through payment-related interfaces. Preserving the stored value meant examining those conversions together.

The examples use invented values and a simplified contract, rather than a private product’s schema.

## An amount needs a unit

Suppose an API returns an amount of `1250`. The value is incomplete until the caller knows the unit. It could mean 1,250 major currency units, 12.50 in a currency with two decimal places, or a token quantity with another scale. The digits alone cannot carry that meaning.

Specify the currency and scale. A field named `amountMinor` helps identify its representation, but the contract must still define the accepted currency and units.

Avoid treating every currency as “cents.” Support one currency explicitly or retain the scale information needed by every supported currency.

## Serialization can discard information

JavaScript numbers use a representation with a finite safe integer range. MDN documents the largest safe integer as [2⁵³ − 1](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Global_Objects/Number/MAX_SAFE_INTEGER). Parsing a larger integer into a number can make different integer values indistinguishable. That is a transport concern when a client receives a precise value as a JSON number.

Converting the decimal string `9007199254740993` to a JavaScript number loses its exact integer value. Converting back to a string cannot recover the discarded digit:

```typescript
Number("9007199254740993").toString();
// "9007199254740992"

BigInt("9007199254740993").toString();
// "9007199254740993"
```

Ordinary decimal arithmetic raises a related but distinct problem. Values such as 0.1 and 0.2 do not have exact finite binary floating-point representations. An application's rounding policy may hide the visible difference, but the policy needs to be deliberate. Formatting to two decimal places after every operation is not a substitute for choosing an appropriate arithmetic model.

Use integer minor units for an appropriate fixed-scale domain, or an exact decimal type when the domain requires decimal arithmetic. Preserve that representation through transport and client parsing.

For a two-decimal NGN example, the API can preserve minor-unit digits as a string:

```json
{
  "currency": "NGN",
  "amountMinor": "1250"
}
```

This represents 12.50 major units. Validate the string, retain the currency, and convert to an exact internal representation before doing arithmetic.

## A string is not a validation strategy

Choose a canonical form for the operation. A non-negative integer amount might accept decimal digits without grouping separators, whitespace, or a plus sign. A signed balance and a strictly positive payment request need different validation.

Reject malformed input before arithmetic. Letting `Number`, `parseFloat`, or a display library interpret it can make clients accept different contracts.

An arbitrary-precision integer still needs domain bounds. Its representable range does not establish that a transaction size is valid or that another system can accept it.

## Parse once at a boundary

Parse the transport string once at the boundary, calculate in the chosen exact representation, and serialize back to a canonical string. An illustrative parser for non-negative integer minor units looks like this:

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

This validates the representation. The caller still applies the operation’s currency, positivity, and maximum-amount rules.

Keep sorting and arithmetic separate from display formatting. Lexicographic string sorting puts “100” before “2”; numeric coercion can reintroduce precision loss.

Distinguish a malformed response, an amount beyond an operation limit, and an unavailable amount. Replacing all three with zero hides information the user needs.

The server must validate currency, representation, bounds, and business requirements at the operation boundary. Client validation improves the interface but cannot authorise the operation.

## Editing is different from displaying

A formatted amount serves a reader. Editable text captures intent, including an unfinished value.

A person typing `12.` may be about to enter `12.50`. Keep incomplete input distinct from submitted invalid input instead of converting an empty field into zero.

Parse decimal input according to its allowed scale. Converting it to floating point, multiplying, and rounding can discard the precision preserved by the API.

Agree where rounding happens and how split amounts reconcile to the accepted total. Those choices affect product behaviour and should not depend on a helper’s incidental defaults.

## Check the whole journey

Follow ordinary and boundary values through serialization, parsing, display, and submission: zero, the smallest permitted unit, a large integer, an absent value, and excessive decimal places. Also check numeric sorting.

Parsing and serializing a canonical value should preserve it. Display formatting may intentionally change the text, so do not feed that text back into the API parser unless the input contract supports it.
