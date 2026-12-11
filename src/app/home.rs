use crate::components::PageLayout;
use axum::response::{Html, IntoResponse};
use momenta::nodes::DefaultProps;
use momenta::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Deserialize, Serialize)]
struct FeaturedProject {
    name: String,
    description: String,
    url: String,
    homepage: String,
    tags: Vec<String>,
}

fn load_featured() -> FeaturedProject {
    let json = include_str!("./featured.json");
    serde_json::from_str(json).expect("featured.json is valid")
}

pub async fn home_handler() -> impl IntoResponse {
    Html(HomePage::render(&DefaultProps).to_string())
}

#[component]
pub fn HomePage() -> Node {
    let featured = load_featured();

    rsx! {
        <PageLayout title="Home">
            <div class="portfolio-home">
                <section class="hero" aria_labelledby="hero-title">
                    <div class="hero-copy">
                        <div class="hero-intro">
                            <img class="hero-avatar" src="https://github.com/elcharitas.png?size=192" alt="Kehinde Jonathan Irhodia" />
                            <p class="eyebrow">"Software engineer & researcher"</p>
                        </div>
                        <h1 id="hero-title">"Hey, I’m "<span>"Jonathan"</span>"."</h1>
                        <p class="hero-description">"I build "<mark>"systems software"</mark>" and explore "<mark>"biodiagnostics"</mark>". This is a small home for my projects, research, and things I’m figuring out along the way."</p>
                        <div class="hero-actions">
                            <a href="#work" class="primary-link">"Take a look around"<span aria_hidden={true}>"↘"</span></a>
                            <a href="/resume" class="quiet-link">"A little about me"<span aria_hidden={true}>"→"</span></a>
                        </div>
                    </div>
                    <div class="signal-lab" data_signal_lab>
                        <div class="signal-stage">
                            <svg viewBox="0 0 280 240" fill="none" aria_hidden={true} class="signal-diagram">
                                <g class="orbit-outer" stroke="currentColor">
                                    <ellipse cx="140" cy="120" rx="104" ry="40" style="transform: rotate(-28deg); transform-origin: 140px 120px" />
                                    <circle cx="48.2" cy="168.8" r="4" fill="currentColor" />
                                </g>
                                <g class="orbit-inner" stroke="currentColor">
                                    <ellipse cx="140" cy="120" rx="104" ry="40" style="transform: rotate(32deg); transform-origin: 140px 120px" />
                                    <circle cx="228.2" cy="175.1" r="3" fill="currentColor" />
                                </g>
                            </svg>
                            <div class="signal-core"><span class="core-symbol" aria_hidden={true}>"✳"</span></div>
                            <span class="node-label label-code">"code"</span>
                            <span class="node-label label-biology">"biology"</span>
                        </div>
                        <button type="button" class="diagram-control" aria_label="Reverse the orbit animation" data_diagram_toggle>"a little curiosity ↗"</button>
                    </div>
                </section>

                <section id="work" class="portfolio-section" data_reveal aria_labelledby="work-title">
                    <header class="section-heading"><div><h2 id="work-title">"Selected work"</h2></div><a href="/projects" class="quiet-link">"All projects"<span aria_hidden={true}>"↗"</span></a></header>
                    <div class="work-list">
                        <article class="work-row" data_reveal>
                            <div class="work-number">"01"</div>
                            <div class="work-copy"><p class="project-type">"Rust · UI framework"</p><h3><a href={&featured.url} target="_blank" rel="noopener noreferrer">{&featured.name}<span aria_hidden={true}>"↗"</span></a></h3><p>"Component-based interfaces, written in Rust. An ergonomic RSX rendering library for building the web with less overhead."</p><div class="project-links"><a href={&featured.url} target="_blank" rel="noopener noreferrer">"Source code ↗"</a><a href={&featured.homepage} target="_blank" rel="noopener noreferrer">"Documentation ↗"</a></div></div>
                        </article>
                        <article class="work-row" data_reveal>
                            <div class="work-number">"02"</div>
                            <div class="work-copy"><p class="project-type">"Rust · Bioinformatics"</p><h3><a href="https://github.com/elcharitas/bioinformatics_rs" target="_blank" rel="noopener noreferrer">"bioinformatics_rs"<span aria_hidden={true}>"↗"</span></a></h3><p>"Sequence-alignment algorithms and bioinformatics experiments. Exploring the place where computational performance meets biology."</p><div class="project-links"><a href="https://github.com/elcharitas/bioinformatics_rs" target="_blank" rel="noopener noreferrer">"Source code ↗"</a></div></div>
                        </article>
                    </div>
                </section>

                <section id="research" class="portfolio-section directions-section" data_reveal aria_labelledby="directions-title">
                    <div class="section-aside"><h2 id="directions-title">"On my desk"</h2><p>"A few questions I keep coming back to."</p></div>
                    <div class="direction-list">
                        <a href="/projects" class="direction-row"><span class="direction-symbol" aria_hidden={true}>"⌘"</span><div><h3>"Reliable software"</h3><p>"Rust frameworks, data pipelines, developer tools, and the systems underneath them."</p><span class="direction-tags">"Rust / systems / open source"</span></div><span class="row-arrow" aria_hidden={true}>"↗"</span></a>
                        <a href="/publications" class="direction-row"><span class="direction-symbol biology-symbol" aria_hidden={true}>"⊹"</span><div><h3>"Practical diagnostics"</h3><p>"Aptamer biosensors, microfluidic devices, and affordable point-of-care diagnostics."</p><span class="direction-tags">"Biosensors / microfluidics / applied AI"</span></div><span class="row-arrow" aria_hidden={true}>"↗"</span></a>
                    </div>
                </section>

                <section id="writing" class="portfolio-section" data_reveal aria_labelledby="writing-title">
                    <header class="section-heading"><div><h2 id="writing-title">"Notes & essays"</h2></div><a href="/essays" class="quiet-link">"All essays"<span aria_hidden={true}>"↗"</span></a></header>
                    <div class="writing-list">
                        <a href="/essays/taking-the-bull-by-the-horn-with-hashnode-headless" class="writing-row"><time datetime="2023-10-31">"31 OCT 2023"</time><h3>"Taking the Bull by the Horn with Hashnode Headless"</h3><span class="writing-topic">"Web development"</span><span class="row-arrow" aria_hidden={true}>"↗"</span></a>
                        <a href="/essays/the-chatgpt-authorship-dilemma-is-the-ai-model-a-thief" class="writing-row"><time datetime="2023-04-04">"04 APR 2023"</time><h3>"The ChatGPT Authorship Dilemma: Is the AI Model a Thief?"</h3><span class="writing-topic">"Artificial intelligence"</span><span class="row-arrow" aria_hidden={true}>"↗"</span></a>
                        <a href="/essays/improving-the-performance-of-python-backends" class="writing-row"><time datetime="2023-03-10">"10 MAR 2023"</time><h3>"Improving the Performance of Python Backends"</h3><span class="writing-topic">"Systems"</span><span class="row-arrow" aria_hidden={true}>"↗"</span></a>
                    </div>
                </section>

                <section class="portfolio-section about-section" data_reveal aria_labelledby="about-title">
                    <div class="section-aside"><h2 id="about-title">"A bit about me"</h2><a href="/resume" class="quiet-link">"The longer story"<span aria_hidden={true}>"↗"</span></a></div>
                    <div class="about-copy"><p>"A software engineer, biodiagnostics researcher, and open-source builder. I care about reliable tools, practical research, and sharing the path from an idea to something useful."</p><ol class="timeline"><li><time>"2018–2020"</time><p>"Building web applications and developer tools while studying biotechnology."</p></li><li><time>"2021–2024"</time><p>"Professional software engineering, research internships, and the first generation of Rust open-source work."</p></li><li><time>"2025–now"</time><p>"Systems software and research tools, affordable diagnostics, microfluidics, and applied AI."</p></li></ol></div>
                </section>

                <section class="contact-section" data_reveal aria_labelledby="contact-title"><div><h2 id="contact-title">"Something in mind?"</h2><p>"I’m always up for an interesting conversation."</p></div><a href="/connect" class="contact-cta">"Let's talk"<span aria_hidden={true}>"↗"</span></a></section>
            </div>
        </PageLayout>
    }
}
