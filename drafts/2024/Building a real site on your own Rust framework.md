---
title: "Building a real site on your own Rust framework"
period: "2024-09/2024-10"
drafted_at: "2026-12-13"
status: draft
category: engineering
read_time_in_minutes: 4
---

A page can say “not found” while its HTTP status says success. The explanation looks right to a visitor, but software interpreting the response receives a different answer. Rendering content and returning the right protocol information are separate responsibilities.

In September 2024, I began rebuilding [my personal website in Rust](https://github.com/elcharitas/elcharitas.wtf) using [Ngyn](https://github.com/ngyn-rs/ngyn), the framework I was developing. The first version combined Ngyn's Shuttle integration with Hypertext for rendering. Navigation, static assets, shared layouts, and error responses gave those layers a practical job together.

## Routing has to distinguish pages from assets

The site's entry point registered application routes and then a wildcard route for static files:

```rust
#[shuttle_runtime::main]
async fn main() -> ShuttleNgyn {
    let mut app = ShuttleApplication::default();

    register_routes(&mut app);

    // static files
    app.get("/*", handler(static_files));

    Ok(app.into())
}
```

A request now needed an appropriate destination. An image path should produce its asset or a missing-resource response, rather than an unrelated HTML page. A missing page should preserve its status while showing an explanation. Navigation links should lead to routes the application actually serves.

These relationships do not appear in a demonstration that only returns a string from one handler. A framework can make that handler convenient while leaving the application to work around awkward response conversion or fallback behaviour.

The useful distinction is between an application policy and a framework limitation. The site owns its page structure and content. If ordinary requests repeatedly force code around a framework abstraction, that friction may belong in the framework. Repetition unique to one website does not automatically justify a new public API.

## A handler connects application work to a response

During the same period, Ngyn gained asynchronous handlers, asynchronous middleware, and redirect handlers. Each affects how application code participates in handling a request.

An asynchronous request handler may retain values across await points before returning a response. Shared state needs an appropriate lifetime, and the server integration needs to understand the returned value. Rust exposes those constraints through its types, but an ergonomic API still has to make their relationship understandable.

Middleware adds execution around the handler, such as logging or an authentication check. Its order and its ability to stop or continue the request need a clear contract. Otherwise, the application author discovers important behaviour through trial and error.

A complete request exercises these interactions more usefully than syntax alone. A redirect, an early rejection, or a page requiring asynchronous data each tests a different relationship between application code and the server.

## HTML rendering cannot choose an HTTP status

Ngyn handled requests while Hypertext described HTML. The application composed the two, leaving the framework independent of a particular template model.

A shared layout can surround both a normal page and a missing-page explanation. Their markup may look almost identical, but the normal page needs a success status and the missing page needs a missing-resource status. A renderer cannot infer that protocol decision from the heading text.

The application therefore needs to carry the intended status alongside the rendered body. Navigation and reusable layouts belong in presentation code, while the server needs the resulting body and response information. Understanding every component should not be a requirement for delivering the page.

A wrapper can help when it names that stable relationship, such as a page response containing status and content. A wrapper that merely conceals repeated conversions can instead hide friction that the underlying API should address.

## One site cannot represent every consumer

Using my own site shortened the feedback cycle: I could encounter a requirement, adjust the framework, and return to the application. Another developer may have to work around the same limitation or wait for a release. That difference matters when judging whether an escape hatch is acceptable.

A framework can also fit its author's site too closely. A JSON endpoint, a form submission, and a streamed response place different demands on request handling. They provide useful checks before treating a site-specific design as a general solution.

The early website depended on Ngyn's development branch. That made iteration convenient but coupled application behaviour to ongoing framework changes. A stable release or pinned development dependency gives an application a more reproducible relationship when it needs stability.

The practical checks follow the composition users encounter: page status, asset content type, redirects, and missing resources. They establish something different from tests of internal traits or macro expansion.

The site is useful as feedback only while its requirements can expose a real disagreement. Changing a reasonable website requirement to make the framework look complete would remove the evidence needed to improve the API.
