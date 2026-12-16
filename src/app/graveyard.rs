use crate::components::PageLayout;
use axum::response::{Html, IntoResponse};
use chrono::{Duration, Months, NaiveDate, Utc};
use momenta::prelude::*;
use serde::Deserialize;

#[derive(Deserialize)]
struct GraveyardEntry {
    name: String,
    url: Option<String>,
    description: String,
    fork: bool,
    image: Option<GraveyardImage>,
    first_commit: NaiveDate,
    last_commit: NaiveDate,
    last_updated: NaiveDate,
}

#[derive(Deserialize)]
struct GraveyardImage {
    src: String,
    alt: String,
    #[serde(default)]
    dark_background: bool,
}

#[derive(Deserialize)]
struct GraveyardData {
    verified_on: NaiveDate,
    entries: Vec<GraveyardEntry>,
}

impl GraveyardEntry {
    fn qualifies(&self, today: NaiveDate) -> bool {
        let Some(cutoff) = today.checked_sub_months(Months::new(12)) else {
            return false;
        };
        self.last_commit - self.first_commit > Duration::days(7)
            && self.last_updated >= self.last_commit
            && self.last_updated <= cutoff
    }
}

pub async fn graveyard_handler() -> impl IntoResponse {
    Html(GraveyardPage::render(&momenta::nodes::DefaultProps).to_string())
}

#[component]
pub fn GraveyardPage() -> Node {
    let data: GraveyardData =
        serde_json::from_str(include_str!("graveyard.json")).expect("valid graveyard entries");
    let mut entries = data.entries;
    entries.retain(|entry| entry.qualifies(Utc::now().date_naive()));
    entries.sort_by(|a, b| {
        b.last_updated
            .cmp(&a.last_updated)
            .then(a.name.cmp(&b.name))
    });

    rsx! {
        <PageLayout title="Graveyard">
            <div class="py-8 md:py-10 space-y-7">
                <section class="page-heading">
                    <p class="eyebrow">"Past experiments"</p>
                    <h1 class="mt-3 text-4xl md:text-5xl font-semibold text-zinc-950">"Graveyard"</h1>
                    <p class="mt-4 text-base text-zinc-600 max-w-3xl leading-relaxed">
                        "Ideas I spent time building, then left behind. Each has my commits spanning more than a week, followed by at least a year without updates. Forks count, too."
                    </p>
                </section>

                <p class="eyebrow">
                    {format!("{} past experiments · History checked ", entries.len())}
                    <time datetime={data.verified_on.to_string()}>{data.verified_on.format("%b %d, %Y").to_string()}</time>
                </p>
                <div class="graveyard-list">
                    {entries.iter().map(|entry| {
                        <article class="graveyard-entry">
                            <div class="graveyard-entry-copy">
                                <p class="eyebrow">{if entry.fork { "My fork" } else if entry.url.is_none() { "Private project" } else { "Project" }}</p>
                                <h2>
                                    {if let Some(url) = &entry.url {
                                        rsx! {
                                            <a href={url.as_str()} target="_blank" rel="noopener noreferrer">
                                                {entry.name.as_str()}<span aria_hidden={true}>" ↗"</span>
                                            </a>
                                        }
                                    } else {
                                        rsx! { <span>{entry.name.as_str()}</span> }
                                    }}
                                </h2>
                                <p class="graveyard-description">{entry.description.as_str()}</p>
                                <div class="graveyard-dates">
                                    <p>
                                        "My commits: "
                                        <time datetime={entry.first_commit.to_string()}>{entry.first_commit.format("%b %Y").to_string()}</time>
                                        " to "
                                        <time datetime={entry.last_commit.to_string()}>{entry.last_commit.format("%b %Y").to_string()}</time>
                                    </p>
                                    <p>"Last updated "<time datetime={entry.last_updated.to_string()}>{entry.last_updated.format("%b %d, %Y").to_string()}</time></p>
                                </div>
                            </div>
                            {when!(let Some(image) = &entry.image =>
                                <img class={if image.dark_background { "graveyard-image graveyard-image-dark" } else { "graveyard-image" }} src={image.src.as_str()} alt={image.alt.as_str()} width="112" height="112" loading="lazy" decoding="async" />
                            )}
                        </article>
                    })}
                </div>
                {if entries.is_empty() {
                    rsx! { <p role="status" class="text-sm text-zinc-600">"No past experiments are listed yet."</p> }
                } else {
                    rsx! { <></> }
                }}
            </div>
        </PageLayout>
    }
}

pub async fn image_handler(
    axum::extract::Path(name): axum::extract::Path<String>,
) -> axum::response::Response {
    use axum::http::{StatusCode, header};

    let (content_type, bytes): (&str, &[u8]) = match name.as_str() {
        "ace-referral.svg" => (
            "image/svg+xml",
            include_bytes!("../../public/graveyard/ace-referral.svg"),
        ),
        "ava-area.jpeg" => (
            "image/jpeg",
            include_bytes!("../../public/graveyard/ava-area.jpeg"),
        ),
        "bnbit.png" => (
            "image/png",
            include_bytes!("../../public/graveyard/bnbit.png"),
        ),
        "buffdoge.png" => (
            "image/png",
            include_bytes!("../../public/graveyard/buffdoge.png"),
        ),
        "chakra-ui-svelte.svg" => (
            "image/svg+xml",
            include_bytes!("../../public/graveyard/chakra-ui-svelte.svg"),
        ),
        "cogniverse.svg" => (
            "image/svg+xml",
            include_bytes!("../../public/graveyard/cogniverse.svg"),
        ),
        "consuma.svg" => (
            "image/svg+xml",
            include_bytes!("../../public/graveyard/consuma.svg"),
        ),
        "cuevinci.jpg" => (
            "image/jpeg",
            include_bytes!("../../public/graveyard/cuevinci.jpg"),
        ),
        "gaia.png" => (
            "image/png",
            include_bytes!("../../public/graveyard/gaia.png"),
        ),
        "generousli.png" => (
            "image/png",
            include_bytes!("../../public/graveyard/generousli.png"),
        ),
        "harbor.png" => (
            "image/png",
            include_bytes!("../../public/graveyard/harbor.png"),
        ),
        "juicypay.svg" => (
            "image/svg+xml",
            include_bytes!("../../public/graveyard/juicypay.svg"),
        ),
        "juniper.png" => (
            "image/png",
            include_bytes!("../../public/graveyard/juniper.png"),
        ),
        "krypto-koffee.svg" => (
            "image/svg+xml",
            include_bytes!("../../public/graveyard/krypto-koffee.svg"),
        ),
        "laciudad.jpg" => (
            "image/jpeg",
            include_bytes!("../../public/graveyard/laciudad.jpg"),
        ),
        "mangako.png" => (
            "image/png",
            include_bytes!("../../public/graveyard/mangako.png"),
        ),
        "metafloki.png" => (
            "image/png",
            include_bytes!("../../public/graveyard/metafloki.png"),
        ),
        "microcoin.png" => (
            "image/png",
            include_bytes!("../../public/graveyard/microcoin.png"),
        ),
        "mjolnir.svg" => (
            "image/svg+xml",
            include_bytes!("../../public/graveyard/mjolnir.svg"),
        ),
        "murder-nft.png" => (
            "image/png",
            include_bytes!("../../public/graveyard/murder-nft.png"),
        ),
        "muxifi.svg" => (
            "image/svg+xml",
            include_bytes!("../../public/graveyard/muxifi.svg"),
        ),
        "nuron.png" => (
            "image/png",
            include_bytes!("../../public/graveyard/nuron.png"),
        ),
        "pandemic-boidsim.png" => (
            "image/png",
            include_bytes!("../../public/graveyard/pandemic-boidsim.png"),
        ),
        "preact-blog.png" => (
            "image/png",
            include_bytes!("../../public/graveyard/preact-blog.png"),
        ),
        "storm-ui.png" => (
            "image/png",
            include_bytes!("../../public/graveyard/storm-ui.png"),
        ),
        "tete.png" => (
            "image/png",
            include_bytes!("../../public/graveyard/tete.png"),
        ),
        "token-manager.png" => (
            "image/png",
            include_bytes!("../../public/graveyard/token-manager.png"),
        ),
        "tradespace.png" => (
            "image/png",
            include_bytes!("../../public/graveyard/tradespace.png"),
        ),
        "watchwith.png" => (
            "image/png",
            include_bytes!("../../public/graveyard/watchwith.png"),
        ),
        _ => return StatusCode::NOT_FOUND.into_response(),
    };

    (
        [
            (header::CONTENT_TYPE, content_type),
            (header::CACHE_CONTROL, "public, max-age=86400"),
        ],
        bytes,
    )
        .into_response()
}
