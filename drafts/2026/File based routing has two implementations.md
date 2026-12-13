---
title: "File based routing has two implementations"
period: "2026-01/2026-02"
drafted_at: "2026-12-13"
status: draft
category: engineering
read_time_in_minutes: 5
---

A typed API client can compile successfully and still request a URL the server does not serve. A filesystem router may derive one URL from a route file while a type generator describes another. Each implementation can look reasonable on its own; their disagreement breaks the client.

I started [Elysia Atlas](https://github.com/elcharitas/elysia-atlas) in January 2026 and [Elysia Treaty Docs](https://github.com/elcharitas/elysia-treaty-docs) the following month. Atlas loads route files and generates TypeScript declarations for their mounted routes. Treaty Docs reads exported application types to produce documentation and client examples. These tools need different descriptions of the same executable API to agree.

## One file supplies several different paths

Consider an application with an `/api` route prefix and a generated declaration at its project root. A route file at `routes/users/[id]/index.ts` contributes several pieces of information:

| Consumer | Information it needs |
| --- | --- |
| Module loader | Where to import the file's exported function |
| Runtime router | The mounted URL pattern, `/api/users/:id` |
| Generated declaration | The handler types associated with that mounted URL |
| Client documentation | How to call the route with a user identifier |

The module import might resemble `./routes/users/[id]/index`. That is not the same string as the public URL. Brackets identify a dynamic segment in the filesystem convention, while the router uses a colon-prefixed parameter.

Atlas's February routing code performs the URL transformation explicitly:

```typescript
const normalizeSeparators = (value: string) => value.replace(/\\/g, "/");

export const toRoutePath = (filePath: string, prefix = "/") =>
	posix
		.join(normalizeSeparators(prefix), normalizeSeparators(filePath))
		.replace(/\/index\.ts$|\.ts$/, "")
		.replace(/\[([^\]]+)\]/g, ":$1");
```

The type generator performs a corresponding transformation when it describes the mounted route. If one includes `/api` and the other omits it, the generated client can describe a URL the runtime never registered.

Windows paths expose another distinction. A backslash can separate filesystem directories, but it should not leak into the public URL. Atlas's February normalization work handled this difference between locating a module and naming an endpoint.

## Generated declarations have a lifecycle

Atlas's loader imports discovered route modules and requires a function as each default export. It mounts that function under the derived URL. The generator then combines the functions' return types with their mounted paths:

```typescript
const autoloadedRoutesType =
	typeIds.length === 0
		? "Elysia"
		: typeIds
				.map(
					([id, path]) => `WithBasePath<ReturnType<typeof ${id}>, "${path}">`,
				)
				.join(" & ");
```

This generated declaration gives TypeScript a module list that a runtime directory scan cannot supply on its own. It also creates another file that can become stale. Adding a route to the server does not help a client whose declaration still describes yesterday's route tree.

Generation therefore needs an agreed place in development and verification. A development command can refresh declarations as files change. A verification command can regenerate them and detect differences. Atlas also sorts filenames before generating output, so unrelated filesystem ordering does not obscure real route changes.

Atlas casts the loaded application to the generated type. That cast relies on the relationship between discovery, registration, and generation; it does not independently prove that those operations agree.

## A client needs a useful subset of server information

Elysia application types contain route information alongside other server context. Atlas uses a helper type named `WithBasePath` to preserve and prefix the routes while resetting other generic parameters. Combining unrelated server-context types through intersections can otherwise produce unusable types and break client constraints.

This is a deliberate projection: the generated type carries the information needed to address an endpoint and describe its requests and responses. It does not preserve every capability of the server. Describing that scope accurately is more useful than claiming that one generated type reproduces the entire application.

## Documentation needs interpretation, too

Treaty Docs examines exported Elysia types through TypeScript analysis. That removes the need for a second handwritten catalog of endpoint shapes, but compiler-generated type descriptions are not automatically readable documentation.

An array type can expand into a structural description containing methods and symbols. Resolved unions can repeat members. Printing all of that detail can bury the response shape a client author needs to understand.

The February updates to Treaty Docs addressed array formatting, duplicate union members, and parameters in generated client paths. The aim was to remove expansion noise while retaining alternatives that change how a caller writes code. A shorter type description is useful only when it preserves that meaning.

The generated examples need the same care. A code sample that cannot compile against the exported application type does not become useful merely because its endpoint heading is correct.

## Agreement needs checks that cross layers

A snapshot of a generated declaration can preserve the same incorrect output indefinitely. It establishes stability, not agreement with the server.

For a parameterized route, a useful fixture connects four outcomes: Atlas mounts the expected URL, the generated type accepts the intended client call, Treaty Docs emits that call, and the request reaches the handler. A raw HTTP request alone cannot verify the client's inferred type. A compiler check alone cannot verify runtime registration.

Invalid route exports also need a clear failure. An apparently complete declaration is misleading if the runtime cannot load one of the modules it describes.

File routing saves registration work by deriving information from conventions. Keeping that convenience dependable requires checking what each consumer derives, rather than assuming that a shared filename produces a shared understanding.
