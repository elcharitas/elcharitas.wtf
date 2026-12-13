---
title: "Moving a Rust website to Workers"
period: "2026-06"
drafted_at: "2026-12-13"
status: draft
category: engineering
read_time_in_minutes: 4
---

# Moving a Rust website to Workers

The Rust build can pass while the platform still runs an older WebAssembly bundle. Source correctness and the artifact that serves a request need their own checks.

In June 2026, I added Cloudflare Workers support to [my Rust website](https://github.com/elcharitas/elcharitas.wtf) and moved essays toward repository-managed Markdown. The migration changed execution, outbound HTTP, build artifacts, and the content lifecycle.

## The entry point exposes the first assumption

A native server process creates its runtime and binds a listener. A Worker receives requests through the host platform’s execution interface. Both return HTTP responses, but they do not own the same lifecycle.

The Worker entry point was the start. Request and response adaptation still had to agree with the application’s routing and asynchronous work.

Share page selection and rendering where their contracts remain the same. Keep host-specific request translation at the adapter boundary.

## Cargo features are part of the deployment design

The June manifest separates WebAssembly dependencies from native dependencies. Native facilities include Tokio and filesystem serving; the Worker target needs a different feature selection.

Default dependency features can assume a native TLS stack, threads, or operating-system facilities. A native build does not establish that the same selection suits WebAssembly.

Keep conditional compilation around host-specific capabilities rather than spreading it through every page.

Compile both intended target configurations. Disabling features until the target compiles is insufficient if the release configuration needs those capabilities.

## Outbound HTTP belongs at an adapter boundary

The fetch adapter illustrates the boundary. These functions from the migration return text through one interface while using the host’s HTTP facility:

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

The common `Option<String>` return type also loses detail. Callers that replace `None` with an empty string can confuse an unavailable source with an empty content collection. Preserve failure information where that distinction affects the product.

Check a successful response, an unsuccessful status, and malformed content. Those separately exercise the transport, failure mapping, and parser.

## Content moved through two different lifecycles

The first repository-managed version embedded the index during compilation. Its fetch function began with:

```rust
let json = include_str!("../blog/posts.json");
```

Later, the site retrieved the index at runtime:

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

An embedded index changes with a build; a remote index changes independently but adds a network dependency. If the index and essay bodies come from different revisions, the listing can disagree with the detail pages.

Validate the relationship between index entries and files. A Markdown file without an entry can be absent from the listing; an entry without a body can send readers to missing content.

## The build artifact is part of the application

The platform executes WebAssembly and its JavaScript glue, not Rust source. The target can compile while deployment configuration still points at an older generated bundle.

Trace the build from source through bindings and entry-point adjustments to the exact file the platform will execute. The declared build must reproduce that artifact.

A local fix in generated output is also fragile if the next source build removes it. Keep the source and artifact lifecycle consistent.

## Verify the requests people actually make

Follow the website’s actual requests: homepage, essay detail, unknown slug, assets, RSS, and sitemap. Check status and content type as well as body text.

An index entry with an unavailable body is a broken publication relationship. An unknown slug is an ordinary missing-resource request. The pages may look similar, but diagnosis needs the distinction.

Follow metadata into RSS too. HTML can remain readable while a missing date or URL changes the feed’s meaning. A successful homepage alone cannot verify the migration.
