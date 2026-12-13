---
title: "Moving a Rust website to Workers"
period: "2026-06"
drafted_at: "2026-12-13"
status: draft
category: engineering
read_time_in_minutes: 10
---

# Moving a Rust website to Workers

In June 2026, I added Cloudflare Workers support to my Rust website and changed how it loaded essays. The work crossed several boundaries: the compilation target, request handling, outbound HTTP, build artifacts, and content storage. The [first Workers-support commit](https://github.com/elcharitas/elcharitas.wtf/commit/3d48b66302fd2e31022ec0c7cd59a4c5b424904f) introduced the Worker entry point and configuration. Further commits adapted the application around that new runtime.

It is tempting to describe this migration as a change of deployment destination. That description misses the work that determines whether the application still behaves correctly. A native server process and a Worker do not expose the same execution environment, even when both ultimately return HTTP responses.

This retrospective follows the repository changes from that month. It does not claim a measured latency improvement, a cost reduction, or current production readiness. Those claims would require deployment evidence and measurements beyond the code history. The useful lesson here is how to identify which assumptions belong to the application and which belong to the runtime hosting it.

## The entry point exposes the first assumption

A native Rust web application commonly starts a process, creates a runtime, binds a listener, and waits for requests. The host process owns those steps. A Worker receives requests through the platform's execution interface instead. The application has to fit into that interface rather than assuming it controls a listening server.

The migration therefore needed an entry point suitable for WebAssembly and the Worker environment. Adding that file was an important first step, but it was not the whole migration. The request type, response type, and asynchronous execution path also needed to agree with the rest of the application.

This is a useful place to begin any runtime move. Find the code that assumes it owns the process. Then identify what the new host actually calls and what it expects back. That investigation usually gives a clearer migration boundary than searching for every platform-specific import at once.

The shared application should retain responsibilities that remain meaningful in both environments: selecting a page, building content, and constructing the intended response. Runtime-specific code should translate the host's request into that application behaviour and return the result through the supported interface.

Keeping the translation visible also makes failure easier to locate. A route can be correct while the adapter mishandles a request. An adapter can be correct while the page's data fetch fails. Combining both into one large migration function makes those different failures harder to distinguish.

## Cargo features are part of the deployment design

The website's [June dependency configuration](https://github.com/elcharitas/elcharitas.wtf/blob/8821304/Cargo.toml) separates WebAssembly dependencies from native dependencies. The native side includes facilities such as Tokio and filesystem-serving support. The WebAssembly side selects Worker-specific capabilities and adjusted feature sets for shared libraries.

That configuration is executable architecture. A dependency's default features may assume threads, a native TLS stack, or operating-system facilities that the target does not provide in the same way. A successful native build says little about whether that feature combination is appropriate for WebAssembly.

I would review each dependency according to the capability the application needs. An HTTP client is present because the application fetches data. A filesystem library may exist because a native server serves assets. The Worker version may satisfy those needs through a different facility. The dependency should follow the capability boundary instead of staying because the original manifest included it.

Conditional compilation helps when the difference is real. It becomes harder to maintain when it spreads through every page. The aim is to isolate host-specific operations behind a small number of functions while keeping ordinary page construction shared where possible.

The verification should match that design. Compile the native target and the WebAssembly target with their intended feature selections. A target that happens to compile after disabling most functionality is not equivalent to the intended application. The build must exercise the configuration that the release process will actually use.

## Outbound HTTP belongs at an adapter boundary

The site fetches project and essay data over HTTP. The migration's [late-June request code](https://github.com/elcharitas/elcharitas.wtf/blob/9227c98/src/requests.rs) uses a target-specific implementation for fetching text: the Worker path uses the platform fetch interface, while the native path uses Reqwest. The surrounding application receives the text result through a shared function.

This is a useful boundary because the page does not need to know how the host sends an HTTP request. It needs to know whether the fetch succeeded and how to interpret the content. Keeping those questions separate reduces the amount of platform knowledge required in every caller.

However, a common return type can hide too much. If every transport failure becomes an empty string, the caller may interpret an unavailable source as an empty content collection. The interface becomes stable at the cost of losing the distinction between “there are no posts” and “the application could not reach the post source.”

That is a design tradeoff worth making explicit. A personal website may choose a quiet fallback for some sections. It should still preserve enough information to diagnose the failure. A more operational product may need a typed unavailable result and a visible recovery path. The adapter should support the application's actual promise.

I would test the boundary with successful content, an unsuccessful response, and malformed content. These cases answer different questions: can the runtime fetch it, can the adapter report failure, and can the parser reject an invalid document? Treating them as one generic empty state makes the migration appear simpler than its behaviour really is.

## Content moved through two different lifecycles

The same month, I moved essays away from the previous GraphQL integration toward repository-managed Markdown. The [initial repository-managed version](https://github.com/elcharitas/elcharitas.wtf/blob/2b88976/src/requests.rs) embedded the post index at compile time. A later version fetched that index from GitHub at runtime. Those choices have different publication and failure models.

An embedded index travels with the built application. Updating it requires a new build and release, but the application does not need a network request to discover the list. A remotely fetched index can change independently of the deployed binary, but the website now depends on the source being reachable when it needs that data.

Neither choice eliminates consistency work. If the build embeds the index while the application fetches individual essays remotely, the two can represent different revisions. If both are remote but use a moving branch, one request can observe a change that another request has not yet seen. The content system needs a policy for that relationship.

For a small personal site, accepting brief inconsistency may be a reasonable tradeoff. A stronger publication contract could identify a content revision and fetch the index and bodies against it. The important step is to choose the contract deliberately rather than assuming that files in one repository are always observed atomically.

Moving to Markdown also shifts editorial responsibility. Metadata such as titles, dates, and reading times becomes part of a repository workflow. That is convenient for review and version history, but it needs validation. An essay file that exists without an index entry may be unreachable from the listing. An index entry without a matching file can lead readers to a missing page.

## The build artifact is part of the application

Rust source is not the final Worker artifact. The build process needs the WebAssembly output and the JavaScript glue that loads it. A source change can be correct while the generated entry file or packaged artifact remains stale. That makes artifact freshness part of the deployment contract.

I would trace the release path from source to the exact entry file named by the deployment configuration. Which command creates the WebAssembly module? Which command creates its bindings? Does another script adjust the entry point? Which generated files should the workflow commit, package, or ignore? Each answer should agree with the release process.

This is also why a source-only check can miss a migration problem. The target may compile successfully while the deployment points at an older generated bundle. Conversely, a generated file can contain a local fix that the source build cannot reproduce. The reliable state is one in which the declared build produces the artifact the platform will execute.

I would keep build verification separate from live deployment approval. Producing and inspecting an artifact is useful preparation. It does not authorise changing a running service, and it does not establish that the deployed service now matches the artifact. Those are different actions with different evidence.

For this retrospective, the repository history supports the implementation sequence. It shows entry-point changes, target-specific dependencies, fetch adaptation, and content-source changes. It does not provide a substitute for a fresh deployment check, so the article's conclusions stay within that boundary.

## Verify the requests people actually make

A useful migration check follows the website's public behaviour. The homepage should render. An essay should load by slug. Missing content should produce the intended status. Assets should have the expected content types. RSS and sitemap output should continue to describe the content accurately.

These checks matter because a runtime migration can preserve the main page while breaking a secondary response path. A route that returns XML, a static asset, and a rendered HTML page exercise different parts of the adapter. Checking only the homepage gives an incomplete picture of the application's compatibility with its new host.

Consider an essay whose index entry exists but whose Markdown body is unavailable. The listing can render correctly while the detail request fails. A useful check follows the listing's actual link and examines the detail response, including its status. Then it repeats the request with an unknown slug. The two failures may share a visual error page, but they represent different conditions: a broken publication relationship and an ordinary request for absent content. The implementation should retain enough information to distinguish them during diagnosis.

A similar check can follow the content into RSS. If a date or URL disappears during metadata conversion, the HTML page may still look acceptable while the feed loses important meaning. This is why migration verification should follow data into its several outputs, rather than treating every successfully returned body as equivalent evidence.

I would also examine what happens when an upstream content source is unavailable. The runtime may be healthy while a dependency is failing. The product should distinguish those conditions in a way consistent with its design. A website that quietly drops every essay during an upstream failure has remained online without continuing to provide its central function.

The migration becomes manageable when each boundary has a clear question: can the host call the application, can the application fetch its inputs, can the build reproduce the executable artifact, and do the intended requests return the right results? Those questions produce actionable evidence.

The direction I would keep is to preserve application behaviour while making runtime assumptions explicit. A new deployment target is useful when the application can explain how it runs there, how its content changes, and how an operator can tell whether those promises still hold.
