---
title: "File based routing has two implementations"
period: "2026-01/2026-02"
drafted_at: "2026-12-13"
status: draft
category: engineering
read_time_in_minutes: 4
---

# File based routing has two implementations

Your API client can compile against a route the server never mounted. That happens when the runtime router and the generated types interpret the same file differently.

I started [Elysia Atlas](https://github.com/elcharitas/elysia-atlas) in January 2026 and [Elysia Treaty Docs](https://github.com/elcharitas/elysia-treaty-docs) the following month. Atlas loads route files and generates declarations; Treaty Docs produces documentation from exported application types. Both must agree with the API that actually runs.

## Several layers interpret the same path

The February router normalizes filesystem separators, removes the TypeScript suffix or trailing index filename, and converts bracketed segments into route parameters:

```typescript
const normalizeSeparators = (value: string) => value.replace(/\\/g, "/");

export const toRoutePath = (filePath: string, prefix = "/") =>
	posix
		.join(normalizeSeparators(prefix), normalizeSeparators(filePath))
		.replace(/\/index\.ts$|\.ts$/, "")
		.replace(/\[([^\]]+)\]/g, ":$1");
```

The type generator performs the corresponding route transformation. If the runtime mounts `/api/users/:id` while the declaration describes `/users/:id`, the client can compile against an endpoint the application does not serve.

With declarations at the project root, `routes/users/[id]/index.ts` needs a module import resembling `./routes/users/[id]/index` and a route literal `/api/users/:id`. Module identity and public URL identity require different transformations.

| Consumer | Required interpretation |
| --- | --- |
| Module loader | Locate the route's exported function on disk |
| Runtime router | Mount that function under `/api/users/:id` |
| Generated declaration | Preserve the mounted route in the application type |
| Client documentation | Show how a caller supplies the dynamic identifier |

Windows paths make that distinction visible: a filesystem separator is not a URL separator. The February normalization work addressed that boundary explicitly.

## Generated types describe an execution contract

The loader imports each discovered module, requires a function as its default export, and mounts it under the derived path. The generator combines the function return types with their mounted paths:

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

A runtime directory scan does not give TypeScript a fixed module list. Generating declarations makes that list visible, but introduces an artifact that becomes stale when the source changes.

Define when generation runs. Development tooling can refresh the declarations, while verification can regenerate and detect disagreement. Relying on someone to remember leaves callers with a stale contract.

The generator sorts filenames before composing output. Determinism reduces unrelated changes and makes actual route changes easier to review.

The loader’s cast to the generated application type places responsibility on that bridge. It does not independently validate the runtime contract.

## Preserve the information the client needs

`WithBasePath` preserves and prefixes Elysia’s route information while resetting other generic parameters. Intersecting unrelated application-context types can otherwise collapse into unusable types and break client constraints.

Describe the projection’s scope accurately. A client needs paths, request shapes, and responses; the generated route type does not preserve every server capability.

## Documentation is another projection

Treaty Docs uses TypeScript analysis to inspect exported application types. That avoids maintaining a second handwritten endpoint catalog.

Compiler output still needs interpretation. An array can expand into methods and symbols, and type resolution can repeat union members. Printing all that structure adds text without explaining the request or response.

The February work handled array formatting, duplicate union members, and parameters in client paths. The generator must preserve meaningful alternatives while removing resolution noise.

Keep generated client examples executable. A sample that cannot compile against the exported application type fails its purpose even if the endpoint heading is correct.

## Compare behaviour at the boundaries

A snapshot can preserve an incorrect contract. Pair stable-output checks with execution of the behaviour that output describes.

For a parameterized route, connect four checks: the loader mounts the expected URL, the generated type accepts the client call, the documentation emits that call, and the request reaches the handler. Each checks an agreement the others cannot establish.

Reject invalid route exports clearly. Generation should not leave an apparently complete contract when the runtime cannot load part of the application.

File routing reduces registration work only if its runtime, type, and documentation views remain aligned. Test those relationships where the representations meet.
