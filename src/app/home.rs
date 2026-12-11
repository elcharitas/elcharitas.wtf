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
                        <p class="eyebrow hero-intro"><span class="status-dot"></span>"Software engineer × researcher"</p>
                        <h1 id="hero-title"><span class="hero-first-name">"JONATHAN"</span><span>"IRHODIA."</span></h1>
                        <p class="hero-description">"I build "<mark>"systems software"</mark>" and explore "<mark>"biodiagnostics"</mark>". Usually somewhere between a terminal, a research paper, and an idea worth testing."</p>
                        <div class="hero-actions">
                            <a href="#work" class="primary-link">"Explore my work"<span aria_hidden={true}>"↘"</span></a>
                            <a href="/resume" class="quiet-link">"A little about me"<span aria_hidden={true}>"→"</span></a>
                        </div>
                    </div>
                    <div class="signal-lab" data_signal_lab>
                        <div class="signal-caption"><span>"FIG. 01 / CONNECTING THE DOTS"</span><span class="signal-live"><i></i>"LIVE"</span></div>
                        <div class="signal-stage">
                            <span class="diagram-coordinate coordinate-top">"[ 06.52° N / 03.38° E ]"</span>
                            <svg viewBox="0 0 440 340" fill="none" aria_hidden={true} class="signal-diagram">
                                <g class="diagram-grid" stroke="currentColor" style="stroke-width: 0.5">
                                    <path d="M0 70H440M0 170H440M0 270H440M120 0V340M220 0V340M320 0V340" />
                                    <circle cx="220" cy="170" r="130" style="stroke-dasharray: 2 8" />
                                    <circle cx="220" cy="170" r="96" />
                                </g>
                                <g class="orbit-outer" stroke="currentColor">
                                    <ellipse cx="220" cy="170" rx="164" ry="65" style="transform: rotate(-35deg); transform-origin: 220px 170px" />
                                    <circle cx="85.7" cy="264" r="4" fill="currentColor" />
                                    <path d="M210 40H230M220 30V50M210 300H230M220 290V310" />
                                </g>
                                <g class="orbit-inner" stroke="currentColor">
                                    <ellipse cx="220" cy="170" rx="164" ry="65" style="transform: rotate(35deg); transform-origin: 220px 170px" />
                                    <circle cx="354.3" cy="264" r="4" fill="currentColor" />
                                </g>
                                <g class="signal-connections" stroke="currentColor" style="stroke-width: 1.3">
                                    <path d="M86 104L166 170L86 236M354 104L274 170L354 236M86 104H150L220 110L290 104H354M86 236H150L220 230L290 236H354" />
                                </g>
                                <g class="signal-packets" stroke="currentColor" style="stroke-width: 2">
                                    <path d="M86 104L166 170L86 236" />
                                    <path d="M354 104L274 170L354 236" />
                                </g>
                                <g class="signal-nodes" fill="#0a0a0a" stroke="currentColor">
                                    <rect x="73" y="91" width="26" height="26" />
                                    <rect x="341" y="91" width="26" height="26" />
                                    <rect x="73" y="223" width="26" height="26" />
                                    <rect x="341" y="223" width="26" height="26" />
                                    <circle cx="220" cy="170" r="55" />
                                    <circle class="core-pulse" cx="220" cy="170" r="63" style="stroke-dasharray: 2 5" />
                                </g>
                                <g stroke="currentColor" style="stroke-width: 1.5"><path d="M80 104H92M86 98V110M348 104H360M354 98V110M80 236H92M86 230V242M348 236H360M354 230V242" /></g>
                            </svg>
                            <div class="signal-core"><span class="core-symbol">"✳"</span><span>"CURIOSITY"</span></div>
                            <span class="node-label label-top-left">"code"</span>
                            <span class="node-label label-top-right">"research"</span>
                            <span class="node-label label-bottom-left">"systems"</span>
                            <span class="node-label label-bottom-right">"biology"</span>
                            <span class="diagram-coordinate coordinate-bottom">"IDEA → EXPERIMENT → SOMETHING USEFUL"</span>
                        </div>
                        <div class="signal-controls"><span>"Two worlds. One curiosity."</span><button type="button" class="diagram-control" data_diagram_toggle>"Switch the signal ↗"</button></div>
                    </div>
                    <div class="hero-bottom"><span>"Kehinde Jonathan Irhodia / @elcharitas"</span><a href="#work">"Scroll to explore"<span aria_hidden={true}>"↓"</span></a></div>
                </section>

                <section id="work" class="portfolio-section" data_reveal aria_labelledby="work-title">
                    <header class="section-heading"><div><p class="eyebrow">"01 / In the open"</p><h2 id="work-title">"SELECTED WORK"</h2></div><a href="/projects" class="quiet-link">"All projects"<span aria_hidden={true}>"↗"</span></a></header>
                    <div class="work-list">
                        <article class="work-row" data_reveal>
                            <div class="work-number">"001"</div>
                            <div class="work-copy"><p class="project-type">"UI FRAMEWORK / RUST"</p><h3><a href={&featured.url} target="_blank" rel="noopener noreferrer">{&featured.name}<span aria_hidden={true}>"↗"</span></a></h3><p>"Component-based interfaces, written in Rust. An ergonomic RSX rendering library for building the web with less overhead."</p><div class="project-links"><a href={&featured.url} target="_blank" rel="noopener noreferrer">"Source code ↗"</a><a href={&featured.homepage} target="_blank" rel="noopener noreferrer">"Documentation ↗"</a></div></div>
                            <div class="work-art code-art" aria_hidden={true}><span>"<Component>"</span><span>"  { curiosity }"</span><span>"</Component>"</span><i class="code-cursor"></i></div>
                        </article>
                        <article class="work-row" data_reveal>
                            <div class="work-number">"002"</div>
                            <div class="work-copy"><p class="project-type">"BIOINFORMATICS / RUST"</p><h3><a href="https://github.com/elcharitas/bioinformatics_rs" target="_blank" rel="noopener noreferrer">"bioinformatics_rs"<span aria_hidden={true}>"↗"</span></a></h3><p>"Sequence-alignment algorithms and bioinformatics experiments. Exploring the place where computational performance meets biology."</p><div class="project-links"><a href="https://github.com/elcharitas/bioinformatics_rs" target="_blank" rel="noopener noreferrer">"Source code ↗"</a></div></div>
                            <div class="work-art sequence-art" aria_hidden={true}><span>"A T G C A T G C"</span><span>"│ ╳ │ │ ╳ │ │ ╳"</span><span>"T A C G T A C G"</span><div class="sequence-scan"></div></div>
                        </article>
                    </div>
                </section>

                <section id="research" class="portfolio-section directions-section" data_reveal aria_labelledby="directions-title">
                    <div class="section-aside"><p class="eyebrow">"02 / Following the questions"</p><h2 id="directions-title"><span>"CURRENT"</span><span>"DIRECTIONS"</span></h2><p>"Different disciplines. The same drive to make complex things useful."</p></div>
                    <div class="direction-list">
                        <a href="/projects" class="direction-row"><span class="direction-symbol" aria_hidden={true}>"⌘"</span><div><h3>"Reliable software"</h3><p>"Rust frameworks, data pipelines, developer tools, and the systems underneath them."</p><span class="direction-tags">"RUST / SYSTEMS / OPEN SOURCE"</span></div><span class="row-arrow" aria_hidden={true}>"↗"</span></a>
                        <a href="/publications" class="direction-row"><span class="direction-symbol biology-symbol" aria_hidden={true}>"⊹"</span><div><h3>"Practical diagnostics"</h3><p>"Aptamer biosensors, microfluidic devices, and affordable point-of-care diagnostics."</p><span class="direction-tags">"BIOSENSORS / MICROFLUIDICS / APPLIED AI"</span></div><span class="row-arrow" aria_hidden={true}>"↗"</span></a>
                    </div>
                </section>

                <section id="writing" class="portfolio-section" data_reveal aria_labelledby="writing-title">
                    <header class="section-heading"><div><p class="eyebrow">"03 / Notes from the work"</p><h2 id="writing-title">"THINKING OUT LOUD"</h2></div><a href="/essays" class="quiet-link">"All essays"<span aria_hidden={true}>"↗"</span></a></header>
                    <div class="writing-list">
                        <a href="/essays/taking-the-bull-by-the-horn-with-hashnode-headless" class="writing-row"><time datetime="2023-10-31">"31 OCT 2023"</time><h3>"Taking the Bull by the Horn with Hashnode Headless"</h3><span class="writing-topic">"Web development"</span><span class="row-arrow" aria_hidden={true}>"↗"</span></a>
                        <a href="/essays/the-chatgpt-authorship-dilemma-is-the-ai-model-a-thief" class="writing-row"><time datetime="2023-04-04">"04 APR 2023"</time><h3>"The ChatGPT Authorship Dilemma: Is the AI Model a Thief?"</h3><span class="writing-topic">"Artificial intelligence"</span><span class="row-arrow" aria_hidden={true}>"↗"</span></a>
                        <a href="/essays/improving-the-performance-of-python-backends" class="writing-row"><time datetime="2023-03-10">"10 MAR 2023"</time><h3>"Improving the Performance of Python Backends"</h3><span class="writing-topic">"Systems"</span><span class="row-arrow" aria_hidden={true}>"↗"</span></a>
                    </div>
                </section>

                <section class="portfolio-section about-section" data_reveal aria_labelledby="about-title">
                    <div class="section-aside"><p class="eyebrow">"04 / A work in progress"</p><h2 id="about-title"><span>"ALWAYS"</span><span>"BUILDING."</span></h2><a href="/resume" class="quiet-link">"The longer story"<span aria_hidden={true}>"↗"</span></a></div>
                    <div class="about-copy"><p class="about-lede">"Hey, I'm Jonathan."</p><p>"A software engineer, biodiagnostics researcher, and open-source builder. I care about reliable tools, practical research, and sharing the path from an idea to something useful."</p><ol class="timeline"><li><time>"2018–2020"</time><p>"Building web applications and developer tools while studying biotechnology."</p></li><li><time>"2021–2024"</time><p>"Professional software engineering, research internships, and the first generation of Rust open-source work."</p></li><li><time>"2025–now"</time><p>"Systems software and research tools, affordable diagnostics, microfluidics, and applied AI."</p></li></ol></div>
                </section>

                <section class="contact-section" data_reveal aria_labelledby="contact-title"><div><p class="eyebrow">"GOOD WORK STARTS WITH A CONVERSATION"</p><h2 id="contact-title"><span>"HAVE SOMETHING"</span><span>"IN MIND?"</span></h2></div><a href="/connect" class="contact-cta">"Let's talk"<span aria_hidden={true}>"↗"</span></a></section>
            </div>
        </PageLayout>
    }
}
