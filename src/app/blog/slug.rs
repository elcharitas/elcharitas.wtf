use crate::components::{PageLayout, article::format_published_date};
use crate::requests::fetch_post_by_slug_from_github;
use crate::shared::*;
use axum::{
    extract::Path,
    http::{HeaderMap, StatusCode},
    response::{Html, IntoResponse},
};
use comrak::{
    ExtensionOptions, Options, Plugins, RenderOptions, markdown_to_html_with_plugins,
    plugins::syntect::SyntectAdapterBuilder,
};
use lazy_static::lazy_static;
use momenta::prelude::*;
use serde::{Deserialize, Serialize};

lazy_static! {
    static ref HIGHLIGHTER: comrak::plugins::syntect::SyntectAdapter = SyntectAdapterBuilder::new()
        .syntax_set(two_face::syntax::extra_newlines())
        .css()
        .build();
}

#[derive(Default, Serialize, Deserialize)]
pub struct BlogDetailProps {
    pub post: Option<Post>,
    pub slug: String,
}

impl BlogDetailProps {
    async fn load(slug: String) -> Self {
        let post = fetch_post_by_slug_from_github(&slug).await;
        Self { post, slug }
    }
}

pub async fn blog_detail_handler(
    Path(params): Path<PageParams>,
    _headers: HeaderMap,
) -> impl IntoResponse {
    let props = BlogDetailProps::load(params.slug).await;
    let status = if props.post.is_some() {
        StatusCode::OK
    } else {
        StatusCode::NOT_FOUND
    };
    (status, Html(BlogDetailPage::render(&props).to_string()))
}

#[component]
pub fn BlogDetailPage(props: &BlogDetailProps) -> Node {
    let title = props
        .post
        .as_ref()
        .map_or("Blog Post", |p| &p.title)
        .to_string();
    rsx! {
        <PageLayout title={title}>
            {match &props.post {
                Some(post) => {
                    let category = post.tags.first().map(|t| t.name.as_str()).unwrap_or("general");
                    let md_opts = Options {
                        render: RenderOptions { unsafe_: true, ..Default::default() },
                        extension: ExtensionOptions { table: true, strikethrough: true, autolink: true, tasklist: true, ..Default::default() },
                        ..Default::default()
                    };
                    // Hashnode exports images as ![alt](url align="left") — strip the
                    // trailing align attribute so comrak parses it as a valid image.
                    let cleaned_markdown = post.content.as_ref().map(|c| {
                        let mut out = String::with_capacity(c.markdown.len());
                        for line in c.markdown.lines() {
                            if line.trim_start().starts_with("![") {
                                // remove ` align="..."` before the closing )
                                let cleaned = line
                                    .replace(r#" align="left""#, "")
                                    .replace(r#" align="right""#, "")
                                    .replace(r#" align="center""#, "");
                                out.push_str(&cleaned);
                            } else {
                                out.push_str(line);
                            }
                            out.push('\n');
                        }
                        out
                    }).unwrap_or_default();
                    let mut plugins = Plugins::default();
                    plugins.render.codefence_syntax_highlighter = Some(&*HIGHLIGHTER);
                    let html_content = markdown_to_html_with_plugins(&cleaned_markdown, &md_opts, &plugins);
                    rsx! {
                        <article class="max-w-3xl mx-auto py-10 md:py-14">
                            <header class="mb-10 pb-8 border-b border-zinc-900/15">
                                <a href="/essays" class="text-link text-xs">"← All essays"</a>
                                <div class="flex flex-wrap items-center gap-3">
                                    <span class="eyebrow mt-7">
                                        {category}
                                    </span>
                                    {when!(let Some(published_at) = &post.published_at =>
                                        <time datetime={published_at} class="mt-7 text-xs text-zinc-500">{format_published_date(published_at)}</time>
                                    )}
                                    <span class="mt-7 text-xs text-zinc-500">{format!("{} min read", post.read_time_in_minutes)}</span>
                                </div>
                                <h1 class="mt-4 text-4xl md:text-5xl font-semibold text-zinc-950 leading-tight tracking-[-0.035em]">
                                    {&post.title}
                                </h1>
                                <p class="mt-5 text-lg text-zinc-600 leading-relaxed">{&post.brief}</p>
                            </header>

                            <div class="essay-body">
                                <div _dangerously_set_inner_html={html_content} />
                            </div>

                            <footer class="mt-12 pt-8 border-t border-zinc-900/15 space-y-8">
                                <div id="comments-section">
                                    <h2 class="text-xl font-semibold text-zinc-950 mb-5">"Comments"</h2>
                                    <div id="HCB_comment_box"></div>
                                    <link rel="stylesheet" type="text/css" href="https://www.htmlcommentbox.com/static/skins/bootstrap/twitter-bootstrap.css?v=0" />
                                    <script type="text/javascript" id="hcb" _dangerously_set_inner_html={r#"if(!window.hcb_user){hcb_user={};} (function(){var s=document.createElement("script"), l=hcb_user.PAGE || (""+window.location).replace(/'/g,"%27"), h="https://www.htmlcommentbox.com";s.setAttribute("type","text/javascript");s.setAttribute("src", h+"/jread?page="+encodeURIComponent(l).replace("+","%2B")+"&mod=%241%24wq1rdBcg%24Dxb22lGTzRNjgQtkjW3c4%2F"+"&opts=16798&num=10&ts=1782379931181");if (typeof s!="undefined") document.getElementsByTagName("head")[0].appendChild(s);})();"#} />
                                    <script _dangerously_set_inner_html={r#"
(function() {
    var HIDE = [
        '.home-desc', '#hcb-footer', '.hcb-footer', '.hcb-branding', '.hcb-icon',
        '[class*="powered"]', '[class*="htmlcommentbox"]'
    ];
    function purge(root) {
        HIDE.forEach(function(sel) {
            root.querySelectorAll(sel).forEach(function(el) {
                el.style.setProperty('display', 'none', 'important');
                el.style.setProperty('height', '0', 'important');
                el.style.setProperty('overflow', 'hidden', 'important');
            });
        });
        // also hide first h3 which is typically "HTML Comment Box"
        var h3s = root.querySelectorAll('#HCB_comment_box h3');
        if (h3s.length) h3s[0].style.setProperty('display', 'none', 'important');
    }
    var box = document.getElementById('HCB_comment_box');
    if (!box) return;
    purge(box);
    var obs = new MutationObserver(function() { purge(box); });
    obs.observe(box, { childList: true, subtree: true });
})();
                                    "#} />
                                </div>
                            </footer>
                        </article>
                    }
                },
                None => rsx! {
                    <div class="max-w-2xl mx-auto py-16">
                        <p class="eyebrow">"404"</p>
                        <h1 class="mt-3 text-4xl font-semibold text-zinc-950">"Article not found"</h1>
                        <p class="mt-4 text-base text-zinc-600">
                            "The article you're looking for doesn't exist or has been moved."
                        </p>
                        <a
                            href="/essays"
                            class="primary-link mt-7"
                        >
                            "← Back to essays"
                        </a>
                    </div>
                }
            }}
        </PageLayout>
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;
    use crate::app::rss::{RSSPage, RSSProps};
    use crate::components::article::{Article, ArticleProps};
    use crate::requests::parse_post_from_markdown;

    #[test]
    fn highlights_fenced_code_and_preserves_plain_text() {
        for (language, source) in [
            ("rust", "let value = \"<example>\";"),
            ("javascript", "const value = \"<example>\";"),
            ("js", "const value = \"<example>\";"),
            ("typescript", "const value: string = \"<example>\";"),
            ("python", "value = \"<example>\""),
            ("bash", "value=\"<example>\""),
            ("sh", "value=\"<example>\""),
            ("json", "{\"value\": \"<example>\"}"),
            ("yaml", "value: \"<example>\""),
            ("html", "<div title=\"<example>\">Example</div>"),
            (
                "sol",
                "contract Example {\nstring value = \"<example>\";\n}",
            ),
        ] {
            let markdown = format!("```{language}\n{source}\n```\n");
            let post = parse_post_from_markdown("code", &markdown);
            let page = BlogDetailPage::render(&BlogDetailProps {
                post: Some(post),
                slug: "code".to_string(),
            })
            .to_string();
            let code = page
                .split("<pre")
                .nth(1)
                .unwrap()
                .split("</pre>")
                .next()
                .unwrap();
            assert!(code.contains("class=\"string"), "{language}: {code}");
            let text: String = code
                .split('<')
                .filter_map(|part| part.split_once('>').map(|(_, text)| text))
                .collect();
            assert!(text.contains("&lt;example&gt;"), "{language}: {code}");
        }

        for language in ["", "text", "unknown-language"] {
            let markdown = format!("`inline`\n\n```{language}\n<script> & plain text\n```\n");
            let post = parse_post_from_markdown("plain", &markdown);
            let page = BlogDetailPage::render(&BlogDetailProps {
                post: Some(post),
                slug: "plain".to_string(),
            })
            .to_string();
            assert!(page.contains("<code>inline</code>"));
            assert!(page.contains("&lt;script&gt; &amp; plain text"));
        }
    }

    #[test]
    fn preserves_publication_dates_across_essay_views_and_feed() {
        let entries: Vec<serde_json::Value> =
            serde_json::from_str(include_str!("../../../blog/posts.json")).unwrap();
        let mut posts = Vec::new();
        for entry in entries {
            let slug = entry["slug"].as_str().unwrap();
            let date = entry["published_at"].as_str().unwrap();
            let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("blog")
                .join(format!("{slug}.md"));
            let raw = std::fs::read_to_string(path).unwrap();
            let post = parse_post_from_markdown(slug, &raw);
            assert_eq!(post.published_at.as_deref(), Some(date), "{slug}");

            let page = BlogDetailPage::render(&BlogDetailProps {
                post: Some(post.clone()),
                slug: slug.to_string(),
            })
            .to_string();
            let row = Article::render(&ArticleProps {
                post: post.clone(),
                show_read_more: true,
            })
            .to_string();
            for html in [page, row] {
                assert!(html.contains(&format!("datetime=\"{date}\"")), "{slug}");
                assert!(html.contains(&format_published_date(date)), "{slug}");
            }
            posts.push(post);
        }

        let feed = RSSPage::render(&RSSProps { posts }).to_string();
        assert!(feed.contains("Thu, 08 Dec 2022 00:00:00 GMT"));
        assert!(feed.contains("Sat, 30 Apr 2022 00:00:00 GMT"));
    }

    #[test]
    fn reads_legacy_dates_and_omits_unknown_dates() {
        let legacy = "---\ntitle: Original essay\ndatePublished: Tue Oct 31 2023 00:51:05 GMT+0000 (Coordinated Universal Time)\n---\nEssay body.";
        let post = parse_post_from_markdown("original", legacy);
        assert_eq!(post.published_at.as_deref(), Some("2023-10-31"));

        for raw in [
            "Essay body.",
            "---\npublished_at: invalid\n---\nEssay body.",
        ] {
            let post = parse_post_from_markdown("undated", raw);
            assert!(post.published_at.is_none());
            let feed = RSSPage::render(&RSSProps { posts: vec![post] }).to_string();
            assert!(!feed.contains("<pubDate>"));
        }
    }
}
