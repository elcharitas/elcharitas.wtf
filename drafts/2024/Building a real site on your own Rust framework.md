---
title: "Building a real site on your own Rust framework"
period: "2024-09/2024-10"
drafted_at: "2026-12-13"
status: draft
category: engineering
read_time_in_minutes: 4
---

# Building a real site on your own Rust framework

In September 2024, I began rebuilding [my personal website in Rust](https://github.com/elcharitas/elcharitas.wtf) using [Ngyn](https://github.com/ngyn-rs/ngyn), the framework I was developing. The first version combined Ngyn’s Shuttle integration with Hypertext for rendering.

A framework example and a real website place different demands on an API. An example can select the route that best demonstrates a feature. A website needs navigation, missing-page behaviour, shared layouts, static assets, and content that changes. Those requirements are modest, but they arrive together. That combination makes a personal site a useful test application for a framework author.

## An application connects the isolated features

The entry point registered application routes and then a wildcard route for static files:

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

Each answer affects more than routing syntax. A missing image should not become an unrelated HTML page. A missing page should carry the right response status. A navigation link should point to a route the application actually serves. A framework can offer a convenient handler API while still leaving these relationships unclear.

If an ordinary requirement repeatedly forces application code around an abstraction, investigate the framework boundary. If the framework already exposes the needed behaviour, fix the application’s composition.

Keep application-specific policy in the site. Add framework capability when the same friction appears across independent consumers.

## The handler is a contract with the server

During the same period, Ngyn gained asynchronous handlers, asynchronous middleware, and redirect handlers. Each changes how application code participates in a request.

An asynchronous handler needs to retain values across await points and turn its result into a response. Shared state needs an appropriate lifetime. Compiler errors expose those constraints, but the API should make their relationship understandable.

Middleware must define execution order and whether it can stop or continue the request. Without that contract, logging and authentication depend on trial and error.

## Rendering belongs to a different layer

Ngyn handled requests; Hypertext described HTML. The application composed the two. That kept the framework independent of a particular template model.

For example, the same shared layout can surround a normal page and a missing-page explanation. Their rendering structure may be almost identical, but their HTTP meanings differ. The normal page should return success; the missing page needs a missing-resource status. A renderer cannot decide that distinction from the heading text. The application must carry the status alongside the body and preserve both when constructing the response. That small case tests whether the integration keeps presentation and protocol meaning connected.

Navigation and layouts belong in reusable presentation code. Page-specific content belongs with the page. The server needs a response body and protocol information, rather than knowledge of every component.

A wrapper helps when it names a stable concept such as a page response. A wrapper that only conceals repeated conversions can hide friction that belongs in the framework API.

## Check another application

A framework designed around one site can fit that site while imposing awkward assumptions elsewhere. Check a JSON endpoint, a form submission, and a streamed response before generalising the site’s design.

As the framework author, I can repair an abstraction immediately. Another developer may have to work around it or wait for a release. Documentation and compatibility decisions must account for that difference.

## Maintenance tests the public API again

The early site depended on Ngyn’s development branch. That shortened iteration but coupled the application to ongoing changes. A stable release or pinned development dependency makes reproduction easier when the application needs stability.

Verify the composition through observable requests: the expected page status, an asset’s content type, a redirect, and a missing resource. These checks provide different evidence from tests of internal traits or macro expansion.

The application must remain free to disagree with the framework. Changing a reasonable website requirement to make the API look complete would remove the feedback that makes this exercise useful.
