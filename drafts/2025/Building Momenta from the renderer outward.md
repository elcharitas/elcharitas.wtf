---
title: "Building Momenta from the renderer outward"
period: "2025-05/2025-06"
drafted_at: "2026-12-13"
status: draft
category: engineering
read_time_in_minutes: 5
---

# Building Momenta from the renderer outward

[Momenta](https://github.com/elcharitas/momenta) grew out of my move from Next.js to Rust for my portfolio. I wanted HTML-like templates while retaining Rust’s type system. The May and June 2025 implementation shows how the node model shaped the API above it.

## Start with the value a template produces

The renderer starts with one output type:

```rust
pub enum Node {
    /// An HTML element with a tag name, attributes, and children
    Element(Element),
    /// Plain text content
    Text(String),
    /// A group of nodes without a wrapper element
    Fragment(Vec<Node>),
    /// An HTML comment
    Comment(String),
    Empty,
}
```

A component, element, conditional branch, and list can all produce nodes. The renderer handles their common representation instead of maintaining a separate path for every syntax feature.

Conversions make ordinary Rust values usable in templates. Strings become text, vectors become fragments, and an absent option becomes an empty node:

```rust
impl<T> From<Option<T>> for Node
where
    Node: From<T>,
{
    fn from(value: Option<T>) -> Self {
        match value {
            Some(t) => Node::from(t),
            _ => Node::Empty,
        }
    }
}
```

For a navigation list, a fragment contributes items directly inside the `ul` without adding a wrapper. An absent optional entry contributes no node. Those behaviours follow from the representation.

Convenience still has a cost model. The historical iterator conversion collects values into nodes before producing a fragment. Accepting an iterator does not imply lazy output. Measure that allocation if large lists become important.

## Familiar syntax still needs Rust semantics

HTML-like syntax makes the page structure easier to recognise, but the expressions inside it still obey Rust's ownership and lifetime rules. A component that borrows a title has different constraints from one that owns it. A closure that handles an event may need to outlive the scope that created it. Familiar punctuation does not remove those decisions.

Components use a small contract: declared props in, node out.

```rust
pub trait Component {
    /// The type of props this component accepts
    type Props;

    /// Renders the component with the given props
    fn render(props: &Self::Props) -> Node;
}
```

Convenient conversions can make valid calls shorter while moving errors into generated code. Judge the API by how clearly it explains an invalid expression as well as how little syntax a valid expression needs.

Exercise a wrong prop type, a moved borrowed value, and an unmatched tag. They cross different boundaries; diagnostics should identify the relevant one.

## Serialization is a separate correctness problem

The renderer’s `Display` implementation writes elements and attributes, sanitises text, renders fragments without wrappers, and emits nothing for an empty node.

Text, attributes, comments, and explicitly supplied HTML are different output contexts. Appropriate text escaping does not automatically provide a complete policy for every context. A renderer needs to decide where values become plain content and where an API intentionally accepts already structured markup.

The June implementation also has an inner-HTML path. That capability bypasses normal text rendering and needs an explicit trust contract.

Define output-context rules in the renderer. The application decides which content it trusts and whether to expose raw HTML; it should not need a separate sanitising wrapper around every component.

## State introduces time into the model

Reactive state adds execution order to the node model. The signal runtime tracks scopes, dependencies, effects, and pending renders. Its pending-render loop is explicit:

```rust
fn process_pending_renders() {
    loop {
        let scope_to_render = {
            let mut pending = PENDING_SCOPE_RENDERS.lock();
            if pending.is_empty() {
                None
            } else {
                pending.iter().next().copied().map(|scope_id| {
                    pending.remove(&scope_id);
                    scope_id
                })
            }
        };

        match scope_to_render {
            Some(scope_id) => render_scope(scope_id),
            None => break,
        };
    }
}
```

A signal read establishes a dependency; a write makes dependent work eligible to run again. The runtime must coordinate writes during rendering, effects that schedule work, and dependencies a scope no longer uses.

The pending queue gives that coordination a boundary. Dependency tracking alone does not establish a performance advantage; workload and repeated work still need measurement.

Document which reads establish dependencies, when effects run, and what a write during rendering does. Application authors need those rules to avoid accidental feedback loops.

## Server output and browser interaction diverge

The node type stores event information differently according to the WebAssembly feature. Server HTML cannot carry a Rust event closure into the browser by itself.

Asynchronous resources also need a target-specific execution policy. A server request and a browser component have different lifetimes, even when they share a pending-state representation.

Keep the reusable node model separate from browser event attachment and server response construction. Then a missing capability has an identifiable boundary.

## A small consumer can guide the next abstraction

My portfolio gave Momenta an immediate consumer. It contained navigation, repeated cards, page layouts, optional content, and data-driven lists. Those are ordinary interface requirements, which made them useful tests of whether the rendering model reduced application friction.

In June 2025, the site moved from Simple RSX to Momenta. It exercised layouts, lists, optional content, and repeated cards, providing a consumer beyond an isolated counter.

Build the representation first, define its execution model, and then improve the syntax. Otherwise, familiar punctuation can conceal behaviour that the library has not made coherent.
