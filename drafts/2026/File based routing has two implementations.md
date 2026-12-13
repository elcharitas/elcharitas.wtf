---
title: "File based routing has two implementations"
period: "2026-01/2026-02"
drafted_at: "2026-12-13"
status: draft
category: engineering
read_time_in_minutes: 10
---

# File based routing has two implementations

I started Elysia Atlas in January 2026 and Elysia Treaty Docs the following month. Atlas discovers route files and generates route declarations. Treaty Docs examines an application's exported types to produce API documentation and client examples. Together, they expose a useful problem: an API can have one shape at runtime and another shape in the information presented to its callers.

A file router makes route registration convenient by moving part of the configuration into directory names. But once the application offers a typed client, the same route structure must also exist in TypeScript's view of the program. Discovering a file successfully does not establish that the generated declaration describes its mounted URL correctly.

This retrospective concerns the January and February implementations. Later routing capabilities are outside its scope. The engineering question is how to keep the executable route tree, the generated type tree, and the documentation aligned without claiming that one automatically proves the others.

## Several layers interpret the same path

Consider an illustrative file at `users/[id]/index.ts`. A router needs to decide which URL it represents, how a configured prefix changes that URL, and how the file's exported function contributes handlers. A type generator needs to make corresponding decisions when describing the resulting application.

The [February Atlas runtime](https://github.com/elcharitas/elysia-atlas/blob/b5cdc5a85443178d797fa4aa27cad95a75ed1f07/src/index.ts) normalizes path separators, removes a TypeScript suffix or trailing index filename, and converts bracketed segments into parameter segments. Its [type generator](https://github.com/elcharitas/elysia-atlas/blob/b5cdc5a85443178d797fa4aa27cad95a75ed1f07/src/typegen.ts) performs the corresponding route-literal transformation while also calculating type import paths.

Those transformations look small. Their agreement is nevertheless part of the API contract. If the runtime mounts `/api/users/:id` while the declaration describes `/users/:id`, a client can compile against an endpoint that the application does not serve. The implementation can be locally correct in both places while the relationship between them is wrong.

For a concrete example, place the generated declaration at the project root, discover `users/[id]/index.ts` under `routes`, and configure `/api` as the URL prefix. The import needs a module path resembling `./routes/users/[id]/index`; the route type needs `/api/users/:id`. Those strings serve different consumers. Normalizing both by applying one indiscriminate replacement would confuse module identity with public route identity.

| Consumer | Required interpretation |
| --- | --- |
| Module loader | Locate the route's exported function on disk |
| Runtime router | Mount that function under `/api/users/:id` |
| Generated declaration | Preserve the mounted route in the application type |
| Client documentation | Show how a caller supplies the dynamic identifier |

This is one source file with several related outputs, rather than one path string that every layer can reuse unchanged.

Operating-system paths add another layer. A filesystem separator is not necessarily a URL separator. A relative import path also has different requirements from a route literal. Treating all three as interchangeable strings makes a cross-platform problem easy to miss on the author's machine.

The February history includes a Windows-path normalization change, which gives this concern a concrete anchor. I would preserve that distinction in the design: filesystem discovery, module imports, and public URL construction are separate transformations, even when they begin with the same filename.

## Generated types describe an execution contract

Atlas's historical loader imports each discovered route module and requires its default export to be a function. It then mounts that function under the derived path. The generated declarations import those functions as types and combine their return types with a path transformation. This is a bridge between runtime discovery and compile-time information.

The bridge is useful because an unrestricted runtime directory scan does not naturally give TypeScript a fixed list of modules. Generating a declaration makes that list visible to the compiler. But generation introduces another artifact that needs refreshing when the source changes. A stale declaration is a stale contract, even if it remains syntactically valid.

I would therefore decide when generation happens and how a build detects disagreement. Running a generator only when someone remembers is a weak lifecycle. A development command can keep declarations current, while a verification step can regenerate and check whether the expected output changed. The important property is that the build has a defined relationship to the generated file.

Deterministic output helps. The historical generator sorts discovered files before assigning imports and composing the declaration. That reduces unrelated changes between runs and makes a meaningful change easier to review. Stable output is a practical maintenance feature, not just a preference for tidy diffs.

There is also a boundary to what the generated type asserts. A declaration can describe the route shape, but it does not execute the route or verify every runtime condition. If the loader casts its result to a generated application type, that cast places responsibility on the generator and its integration checks. It does not provide independent runtime validation.

## Preserve the information the client needs

The [historical `WithBasePath` type](https://github.com/elcharitas/elysia-atlas/blob/b5cdc5a85443178d797fa4aa27cad95a75ed1f07/src/types.ts) extracts and prefixes Elysia's route information. Its accompanying comment explains why other generic parameters are reset rather than intersected indiscriminately: combining unrelated application context types can collapse into unusable types and break client constraints.

That is an instructive tradeoff. A type transformation should preserve the information required by its consumer. Trying to carry every internal detail through a composition can make the result less useful, especially when those details do not share a coherent intersection.

However, discarding information also needs an explicit scope. A route projection is useful for a client that needs paths, request shapes, and responses. Its author should describe that scope accurately, rather than promising to preserve every server capability. The transformation's purpose defines the guarantee it can reasonably make.

I would review such a type with examples that exercise the consumer's actual operations. A static endpoint, a parameterized endpoint, an endpoint under a prefix, and a route returning a structured response provide different evidence. A test that merely declares the generated type without calling through it may miss the relationship the client depends on.

The runtime counterpart matters just as much. The example client should make a request to the application through the derived path and receive the intended response. That closes the loop between filename, registration, declaration, and client usage. The developer can then examine each layer when an example fails.

## Documentation is another projection

Treaty Docs adds a human reader to the same contract. Its [February implementation](https://github.com/elcharitas/elysia-treaty-docs/blob/7c0f5115aa209760d1f35cca062ba30ea233bfa0/src/index.ts) uses TypeScript analysis to inspect exported application types and generate documentation. This avoids asking an author to rewrite every route's request and response types by hand.

But a compiler's internal representation is not automatically good documentation. A simple array can expand into a large structural description containing methods and symbols. A union can contain repeated members after type resolution. An SDK path can be valid TypeScript while still being the wrong way to address a parameterized route.

The project's February history records work on array formatting, duplicate union members, and parameter generation in client paths. These changes show why a documentation generator needs semantic decisions as well as text output. The goal is to preserve what the caller needs to understand, not to print every detail the compiler can expose.

For example, an array of records should remain recognisable as an array of records. Expanding every inherited method creates more text without improving the contract. A response union should retain meaningful alternatives while removing resolution noise. Simplification is useful when it preserves the distinctions that affect a caller's code.

I would keep generated documentation examples executable where practical. A code sample is a promise about how to use the API. If the generator produces a method chain that cannot compile against the exported application type, the documentation has failed even when every endpoint heading is present.

## Compare behaviour at the boundaries

The most valuable checks connect two representations. Runtime path construction should agree with type-generation path construction. Generated declarations should support the intended client calls. Documentation examples should use those same calls. The application should serve the route the example describes.

This suggests a focused verification set rather than a large collection of snapshots. A fixture can place routes under several directories and include a configured prefix. A second can use a dynamic segment. A third can exercise path separators in the pure transformation functions. Each fixture targets a specific place where the representations might disagree.

Snapshots remain useful for stable generated output, but they need interpretation. A snapshot can preserve an incorrect contract indefinitely. It should sit alongside a check of the behaviour the output is meant to describe. Otherwise, a generator can pass because it continues producing the same mistake.

For that parameterized example, a useful fixture connects four checks. The loader mounts the expected URL. The generated application type accepts the intended client call. The documentation emits that call with the required parameter input. A request made through the client reaches the handler. Removing any one check leaves a particular disagreement invisible. A formatting snapshot cannot establish runtime registration, while a successful raw HTTP request cannot establish the client's inferred contract.

These fixtures should use stable, small route definitions. Large application fixtures can fail for unrelated reasons and make the generator difficult to maintain. The goal is to preserve one semantic relationship per fixture, with enough execution to show that the relationship exists. When a new path convention arrives, the same fixture structure gives the author a clear place to define its intended meaning.

The lifecycle also needs a failure policy. If a route module has an invalid export, the historical runtime rejects it. The generation path should not silently produce an apparently complete contract that hides that missing route. An explicit failure is easier to diagnose than a client whose type surface and server surface diverge without explanation.

For production use, I would also make the selected source directory and output path clear in tooling messages. Generating against the wrong directory can produce perfectly valid but irrelevant declarations. A useful command reports what it inspected and which artifact it wrote, giving the developer evidence that the command generated the intended contract.

## Convenience should leave one understandable API

File routing removes repetitive registration, but it also makes directory conventions part of the public behaviour. A typed client adds a compile-time description of that behaviour. Documentation adds a human description. All three need a defined relationship to the same source.

The engineering work is therefore larger than finding files and importing them. It includes path semantics, type projection, artifact freshness, readable output, and checks that connect those layers. These responsibilities are manageable when they remain explicit. They become difficult when the convenience API implies more agreement than the implementation has established.

I would keep the router small and make the relationships easy to test. The best outcome is that a developer can move from a route file to a client call without reconstructing several hidden transformations. When the representations disagree, the tooling should identify the boundary rather than leaving the caller with a mysterious missing endpoint.

That is the direction Atlas and Treaty Docs make useful to examine. Their value comes from reducing duplicated API knowledge while preserving the meaning of the executable application. The generated artifact earns trust when its relationship to that application is observable and repeatable.
