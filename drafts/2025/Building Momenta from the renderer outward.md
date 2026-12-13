---
title: "Building Momenta from the renderer outward"
period: "2025-05/2025-06"
drafted_at: "2026-12-13"
status: draft
category: engineering
read_time_in_minutes: 5
---

I wanted to write HTML-like pages in Rust without giving up Rust's type system. That became the starting point for [Momenta](https://github.com/elcharitas/momenta) while I moved my portfolio from Next.js. The May and June 2025 implementation shows why the shape of rendered output mattered as much as the template syntax.

A template had to produce something a renderer could handle consistently. Elements, strings, conditional content, and lists could not remain unrelated special cases. Momenta represented them as an output tree whose individual items shared one type.

## A node gives different expressions a common result

Momenta's HTML renderer uses a `Node` enum for items in that tree:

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

An element contains its children. Text contributes content. A fragment groups nodes without introducing an HTML wrapper, and an empty node contributes nothing. A component can therefore return the same output type as an ordinary element or conditional branch.

Conversions make Rust values usable inside templates. For example, this conversion turns an optional value into either its corresponding node or an empty node:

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

That matters for a navigation list with an optional entry. The absent entry produces no node, while a fragment can contribute several list items directly inside a `ul`. The application does not need an extra `div` just to accommodate a conditional expression.

Convenient syntax still has a cost. Momenta's iterator-to-node conversion collects values before producing a fragment. Accepting an iterator does not make output lazy. If a large list becomes expensive, the allocation and rendering work need measurement rather than an assumption based on the call's appearance.

## HTML-like syntax still follows Rust's rules

Expressions inside a template retain Rust's ownership and lifetime requirements. A component that borrows a title has different constraints from one that owns it. An event-handler closure may need to outlive the function that created it.

The component contract makes input and output explicit:

```rust
pub trait Component {
    /// The type of props this component accepts
    type Props;

    /// Renders the component with the given props
    fn render(props: &Self::Props) -> Node;
}
```

The macro can make a component call pleasant to read, but it still has to preserve that contract. Extra conversions may shorten valid calls while moving mistakes into generated code, where an error becomes harder to understand.

Invalid examples reveal this problem. A wrong prop type, a moved borrowed value, and an unmatched tag fail for different reasons. Useful diagnostics point to the relevant source expression instead of making every mistake look like a failure inside macro expansion.

## Rendering requires rules for each output context

Momenta's `Display` implementation turns the node tree into HTML. It writes elements and attributes, sanitises text, renders fragments without wrappers, and emits nothing for an empty node.

Text, attribute values, comments, and raw HTML have different interpretation rules. Escaping suitable for a text node is not automatically a complete policy for an attribute. A renderer has to make those distinctions wherever it turns values into markup.

The June implementation also exposes an inner-HTML path. That lets a caller supply structured markup instead of ordinary text, so its trust requirement differs from the normal text-rendering path. The application decides which content it trusts; the renderer needs to make clear which operation bypasses text escaping.

Keeping those rules in the rendering layer avoids asking every component author to invent a separate sanitising wrapper.

## Reactive values introduce execution order

Momenta represents a changing value as a signal. Its runtime tracks which parts of an interface read each signal and schedules them for rendering again when necessary. The pending-render loop makes that scheduling explicit:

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

A signal read creates a dependency between a value and a rendering scope. A write can make that scope eligible to run again. The runtime must also handle changes made during rendering, side effects that schedule more work, and dependencies a scope no longer uses.

The queue gives this coordination a place to happen. It does not establish a performance advantage on its own. The amount of repeated work, update frequency, and allocation patterns still depend on the application.

For an application author, the immediate need is an understandable execution model: which reads establish dependencies, when effects run, and what happens after a write during rendering. Those rules explain how to avoid accidental feedback loops.

## Server HTML and browser interaction do different work

Momenta's node type stores event information differently depending on its WebAssembly feature configuration. A server can serialize a button into HTML, but the resulting string cannot carry a Rust closure into the browser by itself.

Asynchronous resources have a similar distinction. A server request and a browser component have different lifetimes, even when both display a pending state. Reusing the output tree does not imply that both environments execute work in the same way.

The portfolio became a useful consumer when it moved from Simple RSX to Momenta in June 2025. Layouts, navigation, optional content, and repeated cards exercised composition beyond an isolated counter. They gave the syntax a practical job and exposed the behaviour the rendering model needed to support.

That is the order I would preserve: a coherent output representation, an explicit execution model, and then syntax that makes the common cases comfortable. Familiar punctuation is useful when the behaviour underneath it remains understandable.
