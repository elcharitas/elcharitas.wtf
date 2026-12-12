use crate::components::{PageLayout, article::Article};
use crate::requests::fetch_all_posts;
use crate::shared::*;
use axum::{
    extract::Query,
    response::{Html, IntoResponse},
};
use momenta::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
pub struct BlogProps {
    pub posts: Vec<Post>,
}

impl BlogProps {
    async fn load() -> Self {
        Self {
            posts: fetch_all_posts().await,
        }
    }
}

pub async fn blog_handler() -> impl IntoResponse {
    let props = BlogProps::load().await;
    Html(BlogPage::render(&props).to_string())
}

#[component]
pub fn BlogPage(BlogProps { posts }: &BlogProps) -> Node {
    let mut seen_cats = std::collections::HashSet::new();
    let categories: Vec<String> = posts
        .iter()
        .filter_map(|p| p.tags.first().map(|t| t.name.clone()))
        .filter(|c| seen_cats.insert(c.clone()))
        .collect();
    let mut posts_by_year: Vec<(String, Vec<&Post>)> = Vec::new();
    for post in posts {
        let year = post
            .published_at
            .as_deref()
            .and_then(|date| date.get(..4))
            .unwrap_or("Undated")
            .to_string();
        if let Some((_, year_posts)) = posts_by_year.iter_mut().find(|(value, _)| *value == year) {
            year_posts.push(post);
        } else {
            posts_by_year.push((year, vec![post]));
        }
    }

    rsx! {
        <PageLayout title="Essays">
            <div class="py-8 md:py-10 space-y-7">
                <section class="page-heading">
                    <p class="eyebrow">"Writing"</p>
                    <h1 class="mt-3 text-4xl md:text-5xl font-semibold text-zinc-950">"Essays"</h1>
                    <p class="mt-4 text-base text-zinc-600 max-w-3xl leading-relaxed">
                        "I write about software development, product decisions, productivity, and the realities of shipping. "
                    </p>
                </section>

                <div class="space-y-4">
                    <div>
                        <label for="search-input" class="eyebrow">"Search"</label>
                        <input
                            id="search-input"
                            type="text"
                            placeholder="Search essays..."
                            class="minimal-input mt-2"
                        />
                    </div>
                    <div class="flex flex-wrap gap-x-4 gap-y-2">
                        <button data_tag_filter="" class="filter-chip">"All"</button>
                        {categories.iter().map(|cat| {
                            <button data_tag_filter={cat.as_str()} class="filter-chip capitalize">{cat.replace('-', " ")}</button>
                        })}
                    </div>
                </div>

                {if posts.is_empty() {
                    rsx! { <p role="status" class="text-sm text-zinc-600">"Essays are temporarily unavailable. Please try again later."</p> }
                } else {
                    rsx! { <></> }
                }}

                <div id="click_to_load_rows" class="garden-year-list">
                    {posts_by_year.iter().map(|(year, year_posts)| {
                        <section class="garden-year-group" data_year_group>
                            <h2>{year}</h2>
                            <div>
                                {year_posts.iter().map(|post| {
                                    let tag_name = post.tags.first().map_or_else(String::new, |t| t.name.clone());
                                    let search_text = format!("{} {}", post.title, post.brief);
                                    <div data_searchtext={search_text.as_str()} data_tags={tag_name.as_str()}>
                                        <Article post={(*post).clone()} show_read_more />
                                    </div>
                                })}
                            </div>
                        </section>
                    })}
                </div>

                <script _dangerously_set_inner_html={r#"
                (function(){
                  var q='',activeTag=null;
                  function filter(){
                    document.querySelectorAll('[data-searchtext]').forEach(function(el){
                      var text=(el.getAttribute('data-searchtext')||'').toLowerCase();
                      var tags=(el.getAttribute('data-tags')||'').toLowerCase();
                      var ms=!q||text.includes(q);
                      var mt=!activeTag||tags.split(',').some(function(t){return t.trim()===activeTag;});
                      el.style.display=ms?(mt?'':'none'):'none';
                    });
                    document.querySelectorAll('[data-year-group]').forEach(function(group){
                      group.style.display=Array.from(group.querySelectorAll('[data-searchtext]')).some(function(el){return el.style.display!=='none';})?'':'none';
                    });
                  }
                  var s=document.getElementById('search-input');
                  if(s)s.addEventListener('input',function(){q=s.value.toLowerCase().trim();filter();});
                  function setPill(el){
                    document.querySelectorAll('[data-tag-filter]').forEach(function(p){p.removeAttribute('style');});
                    if(el)el.style.cssText='border-color:var(--accent);color:var(--ink);';
                  }
                  document.querySelectorAll('[data-tag-filter]').forEach(function(pill){
                    pill.addEventListener('click',function(){
                      activeTag=(pill.getAttribute('data-tag-filter')||'').toLowerCase()||null;
                      setPill(pill);
                      filter();
                    });
                  });
                  setPill(document.querySelector('[data-tag-filter=""]'));
                })();
                "#} />
            </div>
        </PageLayout>
    }
}

pub async fn infinite_scroll(Query(_query): Query<serde_json::Value>) -> impl IntoResponse {
    ([("Content-Type", "text/event-stream")], String::new())
}
