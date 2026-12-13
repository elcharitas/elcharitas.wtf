---
title: "Money must survive the trip through your API"
period: "2025-11"
drafted_at: "2026-12-13"
status: draft
category: engineering
read_time_in_minutes: 10
---

# Money must survive the trip through your API

In November 2025, my private payment-related work included changes to how numeric values travelled through application interfaces. The details of that product remain private. The general engineering problem is worth examining: a value can be correct in storage and still change meaning before it reaches the person who must use it.

An amount crosses several boundaries. A database stores it, a server serializes it, a client parses it, a component formats it, and a user may edit it before sending it back. Each boundary can introduce an assumption about precision, units, or missing values. A system that validates only the database type has checked one part of the journey.

The examples here use invented values and a simplified contract. They are not excerpts from a private schema or a payment provider integration. The aim is to reason about representation and acceptance without claiming that a particular commercial system suffered a financial incident.

## An amount needs a unit

Suppose an API returns an amount of `1250`. The value is incomplete until the caller knows the unit. It could mean 1,250 major currency units, 12.50 in a currency with two decimal places, or a token quantity with another scale. The digits alone cannot carry that meaning.

A contract should therefore identify the asset or currency and the representation's scale. For a deliberately simple two-decimal example, a response might contain a currency code and an integer string called `amountMinor`. The name helps the reader understand the representation, but the contract must still define which currencies the operation accepts and how the application handles their units.

This becomes important when a product grows beyond its first currency. Treating every amount as “cents” silently assumes a scale that does not apply everywhere. A generic amount abstraction should not erase the information needed to interpret it. If the application supports only one currency, stating that restriction is clearer than pretending the contract is already universal.

Units also affect validation. An amount valid for display may be invalid for an operation. A product might show historical balances with one precision while allowing transfers only in specified increments. The acceptance rule should describe the operation's actual constraint rather than relying on the formatting component to enforce it accidentally.

I would keep the unit visible through the entire internal path. Formatting can turn an amount into readable text at the presentation boundary. Before that boundary, arithmetic and comparison should operate on a representation whose scale is explicit.

## Serialization can discard information

JavaScript numbers use a representation with a finite safe integer range. MDN documents the largest safe integer as [2⁵³ − 1](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Global_Objects/Number/MAX_SAFE_INTEGER). Parsing a larger integer into a number can make different integer values indistinguishable. That is a transport concern when a client receives a precise value as a JSON number.

For example, converting the decimal string `9007199254740993` to a JavaScript number produces a value that cannot preserve that exact integer. Converting the resulting number back to a string does not recover the lost digit. The correct-looking serialization at the end of the path cannot repair a conversion that already discarded information.

Ordinary decimal arithmetic raises a related but distinct problem. Values such as 0.1 and 0.2 do not have exact finite binary floating-point representations. An application's rounding policy may hide the visible difference, but the policy needs to be deliberate. Formatting to two decimal places after every operation is not a substitute for choosing an appropriate arithmetic model.

Integer minor units can be useful when the domain has a fixed scale and bounded values. A decimal type can be useful when the domain requires exact decimal arithmetic at another scale. Both approaches still need explicit transport rules. A precise server value becomes imprecise if the client immediately converts it into a representation that cannot hold it.

That is why a decimal string can be a useful API representation. It preserves the digits across JSON transport. But it is only the start of the contract. The client still needs to know whether the string represents an integer, a fixed-scale decimal, an optional value, or an invalid response.

For example, a deliberately limited contract could describe a non-negative amount in minor units:

```json
{
  "currency": "NGN",
  "amountMinor": "1250"
}
```

Under a two-decimal interpretation, this represents 12.50 major units. The response preserves the integer digits without asking the JSON parser to interpret them as a floating-point number. A receiving application can validate that integer string, convert it to its exact internal representation, and format it for display. It should keep the currency attached throughout those steps. This example defines a representation; the operation still needs its own allowed range and business requirements.

## A string is not a validation strategy

Changing a field from number to string can preserve precision, but it can also permit new ambiguity. An empty string, a localized value, scientific notation, and a plain decimal integer are all strings. The application must decide which forms it accepts.

For an integer minor-unit contract, I would choose one canonical form. For example, non-negative amounts might use decimal digits without grouping separators, whitespace, or a leading plus sign. Whether an operation accepts zero depends on its requirements. Signed balances and strictly positive payment requests should not share an acceptance rule merely because they share a transport type.

The parser should reject invalid forms before arithmetic begins. Accepting a malformed value and hoping that `Number`, `parseFloat`, or a formatting library interprets it appropriately moves domain validation into unrelated conversion behaviour. Different clients can then accept different inputs while believing they implement the same API.

A canonical form matters for comparisons and idempotency as well. If two textual forms represent the same amount, the system needs a rule for whether they identify the same logical request. That rule should come from the amount contract, not from whatever string happened to arrive first.

Range checks remain necessary even when arithmetic uses arbitrary-precision integers. A value can be mathematically representable and still exceed the application's allowed transaction size, a database column's capacity, or an external provider's documented limit. Precision solves one class of problem; it does not authorise every value.

## Parse once at a boundary

After validation, the application should use a representation suitable for its arithmetic. For a fixed-scale integer example, that might be a big integer. The transport string can become an internal amount at the input boundary, stay in that form through calculations, and return to a canonical string at the output boundary.

Repeatedly converting between strings, numbers, and formatted text makes the flow difficult to inspect. A component may sort strings lexicographically. Another may coerce them to numbers. A third may display a missing amount as zero. Each local convenience adds a different interpretation of the same field.

I would make the boundary conversion explicit and keep formatting separate. A list sorted by amount should compare amount values. A search field should apply the product's search rules. A display component should format an already valid amount. The same data can support all three operations without making one component responsible for deciding the domain model.

This also improves error handling. A malformed response is a data-contract failure. A valid amount that exceeds an operation limit is a domain rejection. A missing amount may be a valid unavailable state. Treating all three as a numeric zero makes the interface look stable while concealing information that the user or operator needs.

The server should retain authority over accepted financial operations. Client parsing makes the interface more useful and catches mistakes earlier, but a caller can modify or bypass a browser. The request boundary must validate the currency, representation, range, and relevant business conditions again in the context of the operation.

## Editing is different from displaying

A formatted amount serves a reader. An editable amount captures intent. Combining the two can produce awkward behaviour: grouping separators move the cursor, partially typed decimals appear invalid, and an empty field becomes an unintended zero.

I would allow the form to retain an input state that is not yet a valid amount. A person typing `12.` has not necessarily submitted an invalid transaction; they may be in the middle of entering `12.50`. The form can distinguish incomplete input from a submitted request while making the accepted final format clear.

The conversion from major-unit input to minor units needs the same precision discipline as the API. If the input is a decimal string, parse its decimal structure according to the allowed scale. Converting it to a floating-point number, multiplying, and rounding can reintroduce the uncertainty that the transport contract should avoid.

Rounding deserves an explicit policy when the domain permits it. Which operation rounds? At what stage? In which direction? How are split amounts reconciled so their total agrees with the accepted amount? These questions have product consequences, so the implementation should follow an agreed rule rather than selecting whatever a generic helper happens to do.

The confirmation view should show the interpreted amount and currency before an irreversible action. That gives the user a chance to catch a unit or input mistake. It also creates a clear boundary between the text they entered and the amount the application is asking them to authorise.

## Check the whole journey

A useful test starts with a precise value and follows it through the actual transport and interface path. It should establish that the accepted amount, displayed amount, and subsequent submitted amount agree under the contract. A unit test of a formatting helper cannot provide that evidence alone.

The examples should include ordinary values as well as boundary values. Zero, the smallest permitted unit, a large integer, an absent value, and a value with too many decimal places exercise different assumptions. Sorting a list containing amounts such as 2, 10, and 100 can also reveal whether a component is comparing numeric meaning or textual order.

Round-trip checks are useful when their conditions are clear. Parsing a canonical amount and serializing it again should preserve its canonical representation. Formatting for display may intentionally produce a different string, so a client should not feed that string back into the API parser unless the input contract explicitly supports it.

For a private commercial product, I would keep the tests focused on these observable contracts. There is no need to disclose provider-specific thresholds, internal schema details, or business volumes to explain the engineering principle. Invented fixtures can demonstrate the representation boundary without exposing the product behind it.

## Keep the meaning attached to the value

The most useful change is not merely replacing numeric fields with strings. It is defining what an amount means and preserving that meaning through storage, transport, arithmetic, and interaction. Each layer should have a clear responsibility and enough information to perform it.

I would review an amount field by tracing one value from its source to the final accepted action. At every conversion, I would ask what information can be lost and which rule authorises the interpretation. That review often finds more than a broad instruction to “use a decimal library,” because it follows the actual path through the application.

A payment interface can be visually simple while maintaining a precise internal contract. The user should see an understandable amount and a clear action. The engineering underneath it must preserve the digits, units, and acceptance rules that make that action mean what the user intended.
