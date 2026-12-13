---
title: "Building a real site on your own Rust framework"
period: "2024-09/2024-10"
drafted_at: "2026-12-13"
status: draft
category: engineering
read_time_in_minutes: 10
---

# Building a real site on your own Rust framework

In September 2024, I began a Rust version of my personal website using Ngyn, the web framework I was building. The [initial setup](https://github.com/elcharitas/elcharitas.wtf/tree/1cf6a0f) combined Ngyn, its Shuttle integration, Hypertext, and a small collection of page modules. The application registered routes and served static files. It was a concrete place to discover what the framework made easy and what application code still had to carry.

A framework example and a real website place different demands on an API. An example can select the route that best demonstrates a feature. A website needs navigation, missing-page behaviour, shared layouts, static assets, and content that changes. Those requirements are modest, but they arrive together. That combination makes a personal site a useful test application for a framework author.

The purpose of this retrospective is to examine that relationship. It does not claim that a personal site validates every production workload. It shows how using an API for ordinary application work can reveal the boundaries that a carefully arranged example never reaches.

## An application connects the isolated features

The first version of the Rust site had a familiar shape: application modules, components, public assets, and shared code. Its entry point registered the application routes, then added a wildcard route for static files. That arrangement immediately raises a question that a single-route example can avoid: how does a request become either a page, a public asset, or a missing resource?

Each answer affects more than routing syntax. A missing image should not become an unrelated HTML page. A missing page should carry the right response status. A navigation link should point to a route the application actually serves. A framework can offer a convenient handler API while still leaving these relationships unclear.

The site's history in the following days includes page rewrites, font changes, error-status work, and accessibility attributes. Those commits are evidence of application integration, rather than benchmark results. They show the detail that appears once the output has to behave as a website instead of as a demonstration of a route handler.

For a framework author, that is valuable feedback. If ordinary page code repeatedly needs to reach around the abstraction, the issue may sit at the framework boundary. If the framework already provides the necessary behaviour and the application combines it badly, the problem belongs in the application. Using both makes it easier to distinguish the two.

That distinction also prevents every inconvenience from becoming a new public API. Some repetition is specific to one website. Some friction appears in any application that serves pages and assets. A framework should absorb the second kind when it can do so coherently, while leaving application-specific choices visible.

## The handler is a contract with the server

Around the same period, Ngyn's history records work on [asynchronous handlers](https://github.com/ngyn-rs/ngyn/commit/195b632294b4f94234e6b57a0de5553fc7ba206b), [asynchronous middleware](https://github.com/ngyn-rs/ngyn/commit/293b529be9a71242e325b6ecfbe006e73010f3d9), and [redirect handlers](https://github.com/ngyn-rs/ngyn/commit/82c412f4c9186c5f970f0f11aedea5d59eb3cc53). These capabilities concern how application code participates in a request lifecycle. Their usefulness depends on more than whether a short example compiles.

An asynchronous handler needs a clear ownership story. Values may need to live across an await point. Shared application state needs an appropriate lifetime. The server integration must know how to turn the handler's result into a response. If those rules surface only as difficult compiler errors, the framework has made its implementation constraints part of the user's daily workflow.

Rust makes those constraints explicit, which is useful, but explicitness alone does not produce a good interface. The framework still needs to organise the constraints so common work remains understandable. A person writing a content page should be able to identify what the handler receives, what it returns, and how errors travel to the response.

Middleware introduces another relationship. Code that runs before or after a handler must have an understandable order and a clear ability to continue or stop the request. If an application cannot explain that order, adding logging or authentication can become an exercise in trial and error. The abstraction should help the application author reason about execution.

I would evaluate these APIs using a small set of complete requests. Render a page that needs asynchronous data. Return a redirect. Reject a request before the handler. Produce a missing-page response. Each request tests the interaction between the application's code and the server, which is the actual boundary the framework promises to manage.

## Rendering belongs to a different layer

The early site used Hypertext for HTML generation. Ngyn handled requests; the rendering library described the response body. Keeping those roles separate was useful because it made the application responsible for their composition without requiring the framework to become a template language.

For example, the same shared layout can surround a normal page and a missing-page explanation. Their rendering structure may be almost identical, but their HTTP meanings differ. The normal page should return success; the missing page needs a missing-resource status. A renderer cannot decide that distinction from the heading text. The application must carry the status alongside the body and preserve both when constructing the response. That small case tests whether the integration keeps presentation and protocol meaning connected.

That separation does not remove integration work. A rendered node must become a body. The response needs a content type. A page error needs an appropriate status. Shared layout code must accept page-specific content without forcing every page to repeat the surrounding document. These are small decisions, but their accumulation determines whether application code feels direct or ceremonial.

The site's early component structure offers a practical way to examine the problem. Navigation and layout belong to reusable presentation code. Page-specific content belongs with the page. The server should not need to understand every component to deliver the resulting HTML. A clean boundary lets each layer expose the smallest contract needed by the next.

There is a temptation to solve every integration problem with another wrapper. A wrapper can be useful when it names a stable application concept, such as a page response. It is less useful when it only hides conversions the framework should already make straightforward. The test is whether the wrapper clarifies responsibility or merely conceals friction.

I would also keep browser behaviour in view. Producing HTML from Rust does not by itself explain which interactions require JavaScript, which links work without it, or how forms recover from a failed request. Choosing a server language does not settle the interaction model. The website still needs an explicit design for what happens after the first response.

## Use the application as evidence, with limits

A personal website is attractive as a framework test because the feedback cycle is short. The author can change the framework, update the dependency, and examine the result in a real application. It also contains varied response shapes without requiring a large business domain.

However, those advantages create a risk of overfitting. A framework can become very good at serving its author's site while exposing awkward assumptions to everyone else. The author should therefore check a public API against examples that differ from the site's structure. A JSON endpoint, a form submission, and a streaming response place different demands on the same handler model.

There is also an ownership advantage that other users do not have. As the framework author, I can repair an abstraction when I encounter a limitation. Another application author may have to work around it or wait for a release. That difference should influence documentation and compatibility decisions. An escape hatch that feels acceptable to me may be an expensive dependency for someone else.

This is why I would preserve a clear distinction between what the application proves and what it merely suggests. The site can demonstrate that a particular route-and-rendering arrangement works. It cannot establish the framework's behaviour under every concurrency pattern or deployment environment. Claims about throughput, memory use, or production suitability need separate evidence.

Useful feedback often starts with a concrete observation before it produces a measurement. A page needs too much repeated conversion code. A response status is easy to lose. A shared value is difficult to pass into an asynchronous handler. Each observation can motivate a focused design change without pretending to be a performance result.

## Maintenance tests the public API again

The first successful render is only the beginning. A website accumulates new pages, new dependencies, and changes to content. The framework faces another test whenever the application author returns after some time and tries to understand an earlier decision.

Readable examples help, but the strongest guidance lives in the API's ordinary shape. Function names should identify the action. Return types should explain what the next layer receives. Error paths should remain visible. A framework that requires the author to remember a special sequence for every common operation creates maintenance work even when the code is short.

Dependency choices also deserve attention. The early site used a Git dependency on Ngyn's development branch. That made rapid iteration convenient, but it tied application behaviour to ongoing framework changes. For an experiment, that can be a reasonable tradeoff. For a stable deployment, a pinned revision or release makes the relationship easier to reproduce and debug.

The same principle applies to deployment adapters. A site using a Shuttle integration cannot prove that another server or runtime behaves identically. The adapter carries part of the execution contract. Moving to another environment requires examining that boundary again, even if the page code remains unchanged.

I would keep regression checks close to observable application behaviour. A route returns the intended status. A static asset has the right content type. A page contains its expected navigation. These checks protect the composition that users encounter. They offer different evidence from tests of the framework's internal traits or macro expansion.

## Build something that can disagree with the framework

The value of using my own framework was that the application could expose a disagreement. A website requirement could be reasonable even when the framework made it awkward. That creates an opportunity to improve the API, provided I keep the application as a real consumer instead of turning it into a showcase that avoids every uncomfortable case.

I would use the same method for another developer tool. Build a small application with genuine requirements, keep its compromises visible, and resist changing the requirements just to make the library look complete. Then compare what happens with a second application whose needs differ.

For Ngyn and the Rust site, the useful questions were concrete: how does a request reach a handler, how does rendered content become a response, and where does application policy remain? Answering those questions clearly matters more than reducing a demonstration to the fewest possible lines.

The result I want from this work is an API that survives ordinary use. A framework earns that confidence through the applications that depend on it, the failures they reveal, and the limits its documentation states accurately.
