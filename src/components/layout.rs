use crate::shared::NAVIGATION;
use lazy_static::lazy_static;
use momenta::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct Metadata {
    metadata_base: String,
    title: Title,
    description: String,
    open_graph: OpenGraph,
    robots: Robots,
    twitter: Twitter,
    icons: Icons,
}

#[derive(Debug, Serialize, Deserialize)]
struct Title {
    default: String,
    template: String,
}

#[derive(Debug, Serialize, Deserialize)]
struct OpenGraph {
    title: String,
    description: String,
    url: String,
    site_name: String,
    images: Vec<OpenGraphImage>,
    locale: String,
    #[serde(rename = "type")]
    type_: String,
}

#[derive(Debug, Serialize, Deserialize)]
struct OpenGraphImage {
    url: String,
    width: u32,
    height: u32,
}

#[derive(Debug, Serialize, Deserialize)]
struct Robots {
    index: bool,
    follow: bool,
    google_bot: GoogleBot,
}

#[derive(Debug, Serialize, Deserialize)]
struct GoogleBot {
    index: bool,
    follow: bool,
    #[serde(rename = "max-video-preview")]
    max_video_preview: i32,
    #[serde(rename = "max-image-preview")]
    max_image_preview: String,
    #[serde(rename = "max-snippet")]
    max_snippet: i32,
}

#[derive(Debug, Serialize, Deserialize)]
struct Twitter {
    title: String,
    creator: String,
    card: String,
}

#[derive(Debug, Serialize, Deserialize)]
struct Icons {
    shortcut: String,
}

lazy_static! {
    static ref METADATA: Metadata = Metadata {
        metadata_base: String::from("https://elcharitas.wtf"),
        title: Title {
            default: "Kehinde Jonathan Irhodia | Software engineer and researcher".into(),
            template: "%s | Kehinde Jonathan Irhodia".into(),
        },
        description: "Software engineer and biodiagnostics researcher working across systems, AI, and practical diagnostics.".into(),
        open_graph: OpenGraph {
            title: "Kehinde Jonathan Irhodia | Software engineer and researcher".into(),
            description: "Software engineer and biodiagnostics researcher working across systems, AI, and practical diagnostics.".into(),
            url: String::from("https://elcharitas.wtf"),
            site_name: "elcharitas.wtf".into(),
            images: vec![OpenGraphImage {
                url: String::from("https://elcharitas.wtf/og.png"),
                width: 1920,
                height: 1080,
            }],
            locale: "en-US".into(),
            type_: "website".into(),
        },
        robots: Robots {
            index: true,
            follow: true,
            google_bot: GoogleBot {
                index: true,
                follow: true,
                max_video_preview: -1,
                max_image_preview: "large".into(),
                max_snippet: -1,
            },
        },
        twitter: Twitter {
            title: "Kehinde Jonathan Irhodia".into(),
            creator: "@iamelcharitas".into(),
            card: "summary_large_image".into(),
        },
        icons: Icons {
            shortcut: "/icon.png".into(),
        },
    };
}

#[derive(Default)]
pub struct LayoutProps {
    pub title: String,
    pub children: Vec<Node>,
}

#[component]
pub fn AppLayout(props: &LayoutProps) -> Node {
    let page_title = METADATA.title.template.replace("%s", &props.title);
    rsx! {
        <html lang="en-US" class="scroll-smooth">
            <head>
                <title>{&page_title}</title>
                <meta charset="utf-8" />
                <meta name="title" content={&page_title} />
                <meta name="description" content={&METADATA.description} />
                <meta name="viewport" content="width=device-width, initial-scale=1" />

                <meta property="og:title" content={&METADATA.open_graph.title} />
                <meta property="og:description" content={&METADATA.open_graph.description} />
                <meta property="og:url" content={METADATA.open_graph.url.as_str()} />
                <meta property="og:site_name" content={&METADATA.open_graph.site_name} />
                <meta property="og:image" content={METADATA.open_graph.images[0].url.as_str()} />
                <meta property="og:image:width" content={METADATA.open_graph.images[0].width.to_string()} />
                <meta property="og:image:height" content={METADATA.open_graph.images[0].height.to_string()} />
                <meta property="og:locale" content={&METADATA.open_graph.locale} />
                <meta property="og:type" content={&METADATA.open_graph.type_} />

                <meta name="twitter:title" content={&METADATA.twitter.title} />
                <meta name="twitter:creator" content={&METADATA.twitter.creator} />
                <meta name="twitter:card" content={&METADATA.twitter.card} />
                <meta name="twitter:image" content={METADATA.open_graph.images[0].url.as_str()} />

                <meta name="robots" content={
                    format!(
                        "{}{}",
                        if METADATA.robots.index { "index" } else { "noindex" },
                        if METADATA.robots.follow { ", follow" } else { ", nofollow" }
                    )
                } />
                <link rel="icon" href={&METADATA.icons.shortcut} />
                <link rel="shortcut icon" href={&METADATA.icons.shortcut} />
                <link rel="apple-touch-icon" href={&METADATA.icons.shortcut} />
                <meta name="theme-color" content="#faf9f6" />
                <script _dangerously_set_inner_html={include_str!("../../public/theme.js")} />
                <link rel="stylesheet" href="/styles.css" />
            </head>
            <body class="garden-site">
                <a href="#main-content" class="skip-link">"Skip to content"</a>
                {&props.children}

                <script type="module" src="https://cdn.jsdelivr.net/gh/starfederation/datastar@v1.0.0-beta.11/bundles/datastar.js"></script>
                <script _dangerously_set_inner_html={include_str!("../../public/interactions.js")} />
            </body>
        </html>
    }
}

#[component]
pub fn Navigation() -> Node {
    rsx! {
        <header class="site-header">
            <a href="/" class="site-brand" aria_label="Elcharitas, home"><span class="brand-symbol" aria_hidden={true}>"✳"</span>"elcharitas"<span class="brand-period">"."</span></a>
            <nav class="desktop-nav" aria_label="Primary navigation">
                <a href="/projects" data_nav_href="/projects">"Work"</a>
                <a href="/publications" data_nav_href="/publications">"Research"</a>
                <a href="/essays" data_nav_href="/essays">"Writing"</a>
                <a href="/resume" data_nav_href="/resume">"About"</a>
            </nav>
            <div class="header-actions">
                <button type="button" class="theme-toggle" data_theme_toggle aria_label="Switch to dark theme"><span aria_hidden={true} data_theme_icon>"◐"</span><span data_theme_label>"Dark"</span></button>
                <button type="button" class="motion-toggle" data_motion_toggle aria_label="Pause animations"><span aria_hidden={true}>"Ⅱ"</span></button>
                <a href="https://github.com/elcharitas" class="header-github" target="_blank" rel="noopener noreferrer">"GitHub ↗"</a>
                <div class="mobile-menu">
                    <button type="button" aria_label="Open navigation" aria_expanded={false} data_menu_toggle>"Menu +"</button>
                    <nav id="mobile-navigation" class="mobile-menu-panel" aria_label="Primary navigation" data_menu_panel>
                        <a href="/" data_nav_href="/">"Home"</a>
                        {NAVIGATION.iter().map(|nav| {
                            let label = match nav.href {
                                "/projects" => "Work",
                                "/publications" => "Research",
                                "/essays" => "Writing",
                                "/resume" => "About",
                                _ => nav.name,
                            };
                            <a href={nav.href} data_nav_href={nav.href}>{label}</a>
                        })}
                        <a href="/newsletter" data_nav_href="/newsletter">"Newsletter"</a>
                    </nav>
                </div>
            </div>
        </header>
    }
}

#[component]
pub fn PageLayout(props: &LayoutProps) -> Node {
    rsx! {
        <AppLayout title={&props.title}>
            <div class="garden-layout">
                <Navigation />
                <div class="garden-wrapper">

                    <main id="main-content" class="garden-main" tabindex={-1}>
                        <section class="relative">
                            {&props.children}
                        </section>
                    </main>

                    <footer class="garden-footer">
                        <div class="footer-top"><a href="/" class="footer-wordmark">"elcharitas."</a><p>"Software. Science. A little curiosity."</p><a href="#main-content" class="back-to-top">"Back to top ↑"</a></div>
                        <div class="footer-bottom"><p>"© "{chrono::Utc::now().format("%Y").to_string()}" Kehinde Jonathan Irhodia"</p><nav class="garden-footer-links" aria_label="Elsewhere"><a href="/newsletter">"Newsletter ↗"</a><a href="/adventures">"Timeline ↗"</a><a href="/rss.xml">"RSS ↗"</a><a href="https://linkedin.com/in/elcharitas" target="_blank" rel="noopener noreferrer">"LinkedIn ↗"</a><a href="https://github.com/elcharitas" target="_blank" rel="noopener noreferrer">"GitHub ↗"</a></nav></div>
                    </footer>
                </div>
            </div>
        </AppLayout>
    }
}
