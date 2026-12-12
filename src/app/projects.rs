use crate::components::card::ScrollCard;
use crate::components::{PageLayout, article::ProjectArticle};
use crate::requests::get_all_projects;
use crate::shared::{PageQuery, Project};
use axum::{
    extract::Query,
    response::{Html, IntoResponse},
};
use momenta::prelude::*;
use serde::{Deserialize, Serialize};
use std::cell::RefCell;

thread_local! {
    static PROJECTS: RefCell<Vec<Project>> = const { RefCell::new(Vec::new()) };
}

fn project_year(project: &Project) -> String {
    project
        .updated_at
        .get(..4)
        .filter(|year| year.chars().all(|character| character.is_ascii_digit()))
        .unwrap_or("Undated")
        .to_string()
}

fn group_projects_by_year(projects: &[Project]) -> Vec<(String, Vec<&Project>)> {
    let mut groups: Vec<(String, Vec<&Project>)> = Vec::new();
    for project in projects {
        let year = project_year(project);
        if let Some((_, year_projects)) = groups.iter_mut().find(|(value, _)| *value == year) {
            year_projects.push(project);
        } else {
            groups.push((year, vec![project]));
        }
    }
    groups
}

pub async fn infinite_scroll(Query(query): Query<serde_json::Value>) -> impl IntoResponse {
    let page_query = PageQuery::from_query(Query(query));
    let PageQuery {
        cursor,
        has_next_page,
        ..
    } = page_query;

    if !has_next_page {
        return ([("Content-Type", "text/event-stream")], String::new());
    }

    let page: usize = cursor.parse().unwrap_or(1);
    let projects = get_all_projects(page as u32).await.unwrap_or_default();
    let has_next_page = !projects.is_empty();

    let projects_by_year = group_projects_by_year(&projects);
    let fragment = rsx! {
        <>
            {projects_by_year.iter().map(|(year, year_projects)| {
                <>
                    "event: datastar-merge-fragments\n"
                    "data: selector #click_to_load_rows\n"
                    "data: mergeMode append\n"
                    "data: fragments "
                    <section class="garden-year-group" data_year_group>
                        <h2>{year}</h2>
                        <div>
                            {year_projects.iter().map(|project| {
                                let search_text = format!("{} {}", project.name, project.description);
                                let tags_str = project.tags.join(",");
                                <div data_searchtext={search_text.as_str()} data_tags={tags_str.as_str()}>
                                    <ProjectArticle {..(*project).clone()} />
                                </div>
                            })}
                        </div>
                    </section>
                    "\n\n"
                </>
            })}
            "event: datastar-merge-signals\n"
            "data: onlyIfMissing false\n"
            {format!("data: signals {{'cursor': '{}', 'has_next_page': {}}}\n\n", page + 1, has_next_page)}
        </>
    };

    (
        [("Content-Type", "text/event-stream")],
        fragment.to_string(),
    )
}

#[derive(Serialize, Deserialize)]
pub struct ProjectsProps {
    pub projects: Vec<Project>,
    pub cursor: Option<String>,
    pub has_next_page: Option<bool>,
}

impl ProjectsProps {
    async fn load() -> Self {
        let mut cached_projects = PROJECTS.with_borrow(|projects| projects.clone());

        if cached_projects.is_empty() {
            cached_projects = get_all_projects(1).await.unwrap_or_default();
            PROJECTS.with_borrow_mut(|stored| {
                *stored = cached_projects.clone();
            });
        }

        let has_next_page = !cached_projects.is_empty();
        Self {
            projects: cached_projects,
            cursor: Some("2".to_string()),
            has_next_page: Some(has_next_page),
        }
    }
}

pub async fn projects_handler() -> impl IntoResponse {
    let props = ProjectsProps::load().await;
    Html(ProjectsPage::render(&props).to_string())
}

#[component]
pub fn ProjectsPage(
    ProjectsProps {
        projects,
        cursor,
        has_next_page,
    }: &ProjectsProps,
) -> Node {
    let mut seen_tags = std::collections::HashSet::new();
    let all_tags: Vec<String> = projects
        .iter()
        .flat_map(|p| p.tags.iter().cloned())
        .filter(|t| !t.is_empty() && seen_tags.insert(t.clone()))
        .take(20)
        .collect();
    let projects_by_year = group_projects_by_year(projects);

    rsx! {
        <PageLayout title="Projects">
            <div class="py-8 md:py-10 space-y-7" data_signals={format!("{{'cursor': '{}', 'has_next_page': {}}}", cursor.as_ref().map_or("1", |c| c), has_next_page.unwrap_or(false))}>
                <section class="page-heading">
                    <p class="eyebrow">"Selected work"</p>
                    <h1 class="mt-3 text-4xl md:text-5xl font-semibold text-zinc-950">"Projects"</h1>
                    <p class="mt-4 text-base text-zinc-600 max-w-3xl leading-relaxed">
                        "Open-source contributions and personal experiments across backend systems, tools, and product prototypes. "
                    </p>
                </section>

                <div class="space-y-4">
                    <div>
                        <label for="search-input" class="eyebrow">"Search"</label>
                        <input
                            id="search-input"
                            type="text"
                            placeholder="Search projects..."
                            class="minimal-input mt-2"
                        />
                    </div>
                    {if !all_tags.is_empty() {
                        rsx! {
                            <div class="flex flex-wrap gap-x-4 gap-y-2">
                                <button data_tag_filter="" class="filter-chip">"All"</button>
                                {all_tags.iter().map(|tag| {
                                    <button data_tag_filter={tag.as_str()} class="filter-chip">{tag.replace('-', " ")}</button>
                                })}
                            </div>
                        }
                    } else {
                        rsx! { <></> }
                    }}
                </div>

                <div id="click_to_load_rows" class="garden-year-list" data_fragment_merge_target="$has_next_page">
                    {projects_by_year.iter().map(|(year, year_projects)| {
                        <section class="garden-year-group" data_year_group>
                            <h2>{year}</h2>
                            <div>
                                {year_projects.iter().map(|project| {
                                    let search_text = format!("{} {}", project.name, project.description);
                                    let tags_str = project.tags.join(",");
                                    <div data_searchtext={search_text.as_str()} data_tags={tags_str.as_str()}>
                                        <ProjectArticle {..(*project).clone()} />
                                    </div>
                                })}
                            </div>
                        </section>
                    })}
                </div>
                {if projects.is_empty() {
                    rsx! { <p role="status" class="text-sm text-zinc-600">"Projects are temporarily unavailable. Please try again later."</p> }
                } else {
                    rsx! { <></> }
                }}
                <ScrollCard intersect="@get('/projects/infinite_scroll')" />

                <script _dangerously_set_inner_html={r#"
                (function(){
                  var q='',activeTag=null;
                  function filter(){
                    var hasFilter=q||activeTag;
                    var sc=document.querySelector('[data-on-intersect]');
                    if(sc)sc.style.display=hasFilter?'none':'';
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
