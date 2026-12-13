---
title: "Moving a Rust website to Workers"
period: "2026-06"
drafted_at: "2026-12-13"
status: draft
category: engineering
read_time_in_minutes: 5
---

A Rust application can compile successfully while its deployment still serves an older WebAssembly bundle. Successful compilation and verification of what the hosting platform executes are separate checks.

In June 2026, I added Cloudflare Workers support to [my Rust website](https://github.com/elcharitas/elcharitas.wtf) and moved essays toward repository-managed Markdown. The work changed how requests entered the application, how it fetched content, and how source files became an executable deployment artifact.

## A server process and a Worker have different owners

A native web server commonly starts a process, creates its asynchronous runtime, and binds a listener. A Cloudflare Worker receives requests through an execution interface supplied by the platform. The application still returns HTTP responses, but it no longer owns the same startup and listening steps.

Adding a Worker entry point therefore did not settle every integration question. Requests and responses still needed translation between the host interface and the site's routing code. Page selection and rendering could remain shared where their behaviour stayed the same; host-specific translation needed its own place.

This made dependency selection important. The site's Cargo manifest separated WebAssembly dependencies from native dependencies such as Tokio and filesystem-serving support. Default features in a library can assume a native TLS stack, threads, or operating-system facilities that do not apply to the Worker target in the same way.

A useful build check exercises each intended target configuration. Disabling functionality until WebAssembly compilation succeeds would not establish that the release includes the capabilities the website needs.

## Outbound HTTP needs its own implementation

The website fetches project information and essay content over HTTP. I used a shared `http_get_text` function with target-specific implementations so page code did not need to know which host sent the request:

```rust
#[cfg(target_arch = "wasm32")]
async fn http_get_text(url: &str) -> Option<String> {
    use worker::{Fetch, Method, Request, RequestInit};
    let req = Request::new_with_init(url, RequestInit::new().with_method(Method::Get)).ok()?;
    let mut resp = Fetch::Request(req).send().await.ok()?;
    if resp.status_code() >= 400 {
        return None;
    }
    resp.text().await.ok()
}

#[cfg(not(target_arch = "wasm32"))]
async fn http_get_text(url: &str) -> Option<String> {
    let client = reqwest::Client::builder().build().ok()?;
    let resp = client
        .get(url)
        .header("User-Agent", "elcharitas-wtf")
        .send()
        .await
        .ok()?;
    if !resp.status().is_success() {
        return None;
    }
    resp.text().await.ok()
}
```

The Worker implementation uses the platform's fetch interface. The native implementation uses Reqwest. Both return `Option<String>`, which keeps callers independent of those transport details.

That common return type also removes information. `None` can represent several failures, and a caller that replaces it with an empty string can mistake an unavailable source for an empty collection. Whether that fallback is acceptable depends on what the page promises to show.

Successful content, an unsuccessful HTTP status, and malformed content exercise different parts of the path. The first checks retrieval, the second checks failure mapping, and the third checks the parser. One successful homepage request cannot establish all three behaviours.

## The essay index changed its update policy

The essay list comes from `blog/posts.json`, an index of post metadata. The first repository-managed version embedded that file during compilation. Its fetch function began with this line:

```rust
let json = include_str!("../blog/posts.json");
```

An embedded index changes with the built application. That avoids a network request to discover the essay list, but an index update requires another build and release.

A later version fetched the index from GitHub at runtime:

```rust
pub async fn fetch_all_posts() -> Vec<Post> {
    let url = "https://raw.githubusercontent.com/elcharitas/elcharitas.wtf/main/blog/posts.json";
    let json = http_get_text(url).await.unwrap_or_default();
    serde_json::from_str::<Vec<PostMeta>>(&json)
        .unwrap_or_default()
        .into_iter()
        .map(post_meta_to_post)
        .collect()
}
```

Now the essay list can change independently of the deployed binary, but discovery depends on GitHub being reachable. It also becomes possible for an index request and a body request to observe different content revisions.

For example, a newly listed essay may not be available through the body request yet. A file can also exist without a matching index entry and remain absent from the listing. A repository gives the content version history; it does not automatically make separate reads observe one consistent publication.

The important design choice is how much inconsistency the site accepts and how it explains unavailable content. An index entry with a missing body represents a broken publication relationship. A request for an unknown slug is an ordinary missing-resource request, even if both eventually show a similar error page.

## Generated output belongs in the release path

Cloudflare executes WebAssembly and JavaScript glue produced by the build. The Rust source is not the final artifact. A build can succeed while configuration still points to older generated output, and a manual change to generated output can disappear on the next build.

The release path therefore has to connect source compilation, binding generation, any entry-point adjustments, and the exact file the platform executes. Reproducing that artifact from the declared build is part of establishing what will run.

This is also why request-level verification matters after the build. The homepage, an essay, an unknown slug, an asset, RSS, and the sitemap exercise different response paths. Their status codes and content types matter alongside their visible text.

Metadata needs attention across those outputs too. HTML may remain readable when a date or URL disappears, while RSS loses information a feed reader needs. The migration is understandable when each of these relationships has a clear owner: host adaptation, content retrieval, publication consistency, and artifact generation.
