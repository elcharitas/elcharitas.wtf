---
title: "Building Momenta from the renderer outward"
period: "2025-05/2025-06"
drafted_at: "2026-12-13"
status: draft
category: engineering
read_time_in_minutes: 10
---

# Building Momenta from the renderer outward

Momenta grew out of my attempt to move my portfolio from Next.js to Rust. I wanted an HTML-like way to describe interfaces without making every page feel like a translation exercise. The [June 2025 README](https://github.com/elcharitas/momenta/blob/7a640700f2368ea706966a342b33f456c3d1908f/README.md) records that motivation and presents Momenta as a JSX-like syntax implementation for Rust.

It would be easy to describe this project through its syntax alone. A macro accepts angle brackets, expressions fit inside braces, and a component looks familiar to someone who has written React. But the syntax is only the entrance. The harder design questions concern what the macro produces and how that representation behaves when the application renders, updates, or crosses into a browser.

This retrospective focuses on the May and June 2025 implementation. It does not project later server adapters or hydration features into that period. The useful engineering story is how a small rendering model creates both the possibilities and the constraints of the API above it.

## Start with the value a template produces

The historical [node implementation](https://github.com/elcharitas/momenta/blob/7a640700f2368ea706966a342b33f456c3d1908f/momenta/src/nodes.rs) represents output through a `Node` enum. Its cases include elements, text, fragments, comments, and an empty value. An element carries its tag, attributes, children, and other rendering information. That model gives the macro a concrete target.

The value of that target is composability. A conditional branch can produce an empty node. A list can become a fragment. A component can return a node just as a plain element does. The renderer then handles the common representation instead of requiring a separate rendering path for every syntax feature.

This also makes design decisions visible. Does a component create a wrapper element or return a fragment? What does an absent optional value become? How does the renderer flatten nested lists? The answers affect the resulting document, so they belong in the rendering model rather than being accidental consequences of macro expansion.

The implementation uses conversions from several Rust values into nodes. Strings become text, vectors become fragments, and an absent option becomes an empty node. These conversions reduce ceremony in application code. They also define the boundary of the convenience: the renderer accepts a value because a conversion exists, not because the macro can interpret arbitrary Rust meaning.

Take a list of navigation items with one optional entry. The application wants the list's actual items directly inside a `ul`. A fragment can contribute several nodes without adding a `div`, while an absent option contributes no node. That lets the application express its condition without changing the document's structural relationship. The behaviour comes from the node conversions and fragment renderer, rather than a separate special case for navigation.

The same example exposes a useful limit. A conversion that copies a vector may make the call convenient, but it still performs work. A macro that accepts an iterator does not guarantee that the output remains lazy. The historical iterator conversion collects values into nodes before producing a fragment. That is a concrete allocation decision to measure if large lists become important. Familiar syntax should not conceal the cost model from the library author.

I find this a useful way to evaluate template APIs. Before adding a new syntax form, ask which existing output value it should produce. If the answer requires a new representation, examine that representation first. Otherwise, the macro can accumulate special cases whose behaviour is difficult to explain consistently.

## Familiar syntax still needs Rust semantics

HTML-like syntax makes the page structure easier to recognise, but the expressions inside it still obey Rust's ownership and lifetime rules. A component that borrows a title has different constraints from one that owns it. A closure that handles an event may need to outlive the scope that created it. Familiar punctuation does not remove those decisions.

The component contract in this period uses associated props and a render function returning a node. That is a small surface, which helps make responsibility legible. The component receives its declared input and produces a rendering value. The macro can improve how the call looks while preserving that underlying relationship.

There is a tradeoff between accepting many convenient input forms and keeping compiler diagnostics understandable. Every extra conversion or inferred wrapper can help the common case while making an invalid expression fail farther from its source. I would judge an ergonomic API partly by how it explains a mistake, not only by how short the successful example becomes.

That is especially relevant to procedural macros. A macro can reject mismatched tags or invalid structure early, which is useful. It should also preserve source locations and avoid turning an ordinary type mismatch into a large generated-code error. The quality of the failure path affects whether users can build something beyond the documentation example.

I would therefore develop the syntax with both valid and invalid examples. A nested component with the wrong prop type, an expression that moves a borrowed value, and an unmatched closing tag expose different boundaries. Good diagnostics identify which boundary the author crossed instead of presenting every failure as a parser problem.

## Serialization is a separate correctness problem

The historical renderer implements `Display` for nodes. Elements write their opening tag, attributes, children, and closing tag. Text nodes pass through a sanitising function. Fragments render their children without adding a wrapper. This is compact, readable code, but it also demonstrates why serializing a node tree deserves its own design attention.

Text, attributes, comments, and explicitly supplied HTML are different output contexts. Appropriate text escaping does not automatically provide a complete policy for every context. A renderer needs to decide where values become plain content and where an API intentionally accepts already structured markup.

The June implementation has an explicit inner-HTML path. That provides a useful example of a capability with a different trust contract. Most content should travel through normal text nodes. A caller using a raw-HTML facility needs to know that it bypasses the ordinary text path and must supply suitable input.

Document structure matters as well. An element model that can hold any tag name must still decide how to serialize HTML's special cases. Browser parsing can repair some output, but relying on that repair makes server rendering harder to reason about. Tests should examine the emitted document and its intended meaning, not just whether a string contains the tag name.

I would keep these checks close to the renderer. Adding an application-level sanitising wrapper around every component would spread responsibility through the codebase. The rendering library should define its contexts accurately, while the application remains responsible for deciding which content it trusts and which capabilities it exposes.

## State introduces time into the model

Static rendering asks what a component produces. Reactive state adds another question: what should happen when a value changes? The [signals implementation from June](https://github.com/elcharitas/momenta/blob/7a640700f2368ea706966a342b33f456c3d1908f/momenta/src/signals.rs) tracks scopes, signal dependencies, effects, and pending renders. Those structures turn a value model into an execution model.

A signal read establishes a relationship between state and the scope that uses it. A write can make dependent work eligible to run again. That sounds straightforward until rendering itself changes another signal, an effect schedules work, or a scope no longer needs a dependency it used earlier.

The implementation's explicit pending-render handling is evidence that these relationships need coordination. Running every dependent scope immediately from every write could create nested execution that is difficult to control. Deferring and processing pending work introduces a place where the runtime can organise updates.

However, tracking dependencies does not establish that a reactive model is fast. Performance depends on the workload, allocation patterns, update frequency, and the amount of work repeated. The historical project establishes an implementation approach. A claim that it outperforms another framework would require a separate, reproducible measurement.

The more useful early question is whether the update model is understandable. Which reads establish dependencies? When do effects run? What happens when state changes during a render? An application author needs those answers to avoid accidental feedback loops and to place external work at the correct lifecycle boundary.

## Server output and browser interaction diverge

The historical node type stores event information differently according to the selected WebAssembly feature configuration. That is a concrete reminder that a server-rendered string and a live browser interface have different capabilities. A string can describe an element; it cannot carry a Rust closure into the browser by itself.

An API that looks similar in both environments can still be useful. It lets the application reuse structural ideas while selecting the appropriate execution path. But the documentation should explain which capabilities exist in each target instead of relying on familiar syntax to imply identical behaviour.

This distinction also affects resource loading. An asynchronous value has pending, resolved, and possibly failed states. The runtime must decide where the work runs and what output exists before completion. A server request and a browser component do not necessarily share the same scheduling or lifetime rules.

I would keep target-specific behaviour at explicit boundaries. The node representation can remain broadly reusable. Browser event attachment belongs with browser capabilities. Server response construction belongs with the server integration. That organisation makes the missing capability easier to identify when a component moves between targets.

It also protects the scope of an early library. Supporting static output well is a useful result. Supporting reactive browser updates well is another. Combining them into a coherent application model takes additional work, and a project should describe that progression without treating every familiar API name as proof that the integration is complete.

## A small consumer can guide the next abstraction

My portfolio gave Momenta an immediate consumer. It contained navigation, repeated cards, page layouts, optional content, and data-driven lists. Those are ordinary interface requirements, which made them useful tests of whether the rendering model reduced application friction.

The site's [June 2025 dependency change](https://github.com/elcharitas/elcharitas.wtf/commit/8b412b6) moved it from Simple RSX to Momenta. That is a concrete integration milestone. It does not establish adoption beyond this application, but it shows a consumer using the library for something with more structure than an isolated counter.

A consumer also helps resist speculative abstractions. When a page needs a fragment or an optional attribute, the need is visible. When a proposed feature has no application example, it can remain an experiment until its contract becomes clearer. This keeps the core representation from expanding merely to resemble a larger framework's feature list.

I would preserve that feedback loop while adding consumers with different requirements. A content site stresses serialization and composition. An interactive form stresses state and event lifetimes. A data-heavy view stresses update behaviour. Together, they provide better design evidence than extending one example indefinitely.

The direction I would keep is from representation to execution to syntax. First make the output values coherent. Then make their lifecycle explicit. Finally, make the common application code pleasant to write. That order gives the familiar surface something dependable to stand on, which was the reason to build Momenta in the first place.
