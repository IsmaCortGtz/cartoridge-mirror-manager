use std::fs;
use std::path::{Path, PathBuf};

use pulldown_cmark::{CowStr, Event, HeadingLevel, Options, Parser, Tag, TagEnd, html};
use serde::Serialize;

const CANONICAL_ORDER: &[&str] = &[
    "index",
    "getting-started",
    "docker",
    "portainer",
    "authentication-and-2fa",
    "mirror-protocol",
    "managing-extensions",
    "deployment",
];

#[derive(Clone, Debug, Serialize)]
pub struct DocNavItem {
    pub slug: String,
    pub title: String,
}

#[derive(Clone, Debug, Serialize)]
pub struct DocHeading {
    pub id: String,
    pub level: u8,
    pub text: String,
}

#[derive(Clone, Debug, Serialize)]
pub struct DocPage {
    pub slug: String,
    pub title: String,
    pub markdown: String,
    pub html: String,
    pub headings: Vec<DocHeading>,
}

pub fn list_nav() -> laravel::Result<Vec<DocNavItem>> {
    let dir = docs_dir();
    let mut items = Vec::new();

    for (slug, path) in discover_docs(&dir)? {
        let markdown = fs::read_to_string(&path)
            .map_err(|err| laravel::Error::msg(format!("failed to read doc '{slug}': {err}")))?;
        let title = extract_title(&markdown).unwrap_or_else(|| title_from_slug(&slug));
        items.push(DocNavItem { slug, title });
    }

    items.sort_by(|left, right| {
        let left_rank = CANONICAL_ORDER
            .iter()
            .position(|entry| *entry == left.slug)
            .unwrap_or(usize::MAX);
        let right_rank = CANONICAL_ORDER
            .iter()
            .position(|entry| *entry == right.slug)
            .unwrap_or(usize::MAX);
        left_rank.cmp(&right_rank).then_with(|| left.slug.cmp(&right.slug))
    });

    Ok(items)
}

pub fn load_page(slug: &str) -> laravel::Result<Option<DocPage>> {
    if !is_valid_slug(slug) {
        return Ok(None);
    }

    let dir = docs_dir();
    let Some((_, path)) = discover_docs(&dir)?
        .into_iter()
        .find(|(candidate, _)| candidate == slug)
    else {
        return Ok(None);
    };

    let markdown =
        fs::read_to_string(&path).map_err(|err| laravel::Error::msg(format!("failed to read doc '{slug}': {err}")))?;
    let title = extract_title(&markdown).unwrap_or_else(|| title_from_slug(slug));
    let (rendered_html, headings) = render_markdown_with_toc(&markdown);

    Ok(Some(DocPage {
        slug: slug.to_owned(),
        title,
        markdown,
        html: rendered_html,
        headings,
    }))
}

fn docs_dir() -> PathBuf {
    laravel::config().app.base_path.join("docs")
}

fn discover_docs(dir: &Path) -> laravel::Result<Vec<(String, PathBuf)>> {
    if !dir.is_dir() {
        return Ok(Vec::new());
    }

    let mut found = Vec::new();
    let entries =
        fs::read_dir(dir).map_err(|err| laravel::Error::msg(format!("failed to read docs directory: {err}")))?;

    for entry in entries {
        let entry = entry.map_err(|err| laravel::Error::msg(format!("failed to read docs entry: {err}")))?;
        let path = entry.path();
        if !path.is_file() || path.extension().and_then(|ext| ext.to_str()) != Some("md") {
            continue;
        }
        let Some(stem) = path.file_stem().and_then(|stem| stem.to_str()) else {
            continue;
        };
        if is_valid_slug(stem) {
            found.push((stem.to_owned(), path));
        }
    }

    Ok(found)
}

fn is_valid_slug(slug: &str) -> bool {
    !slug.is_empty()
        && slug.len() <= 96
        && slug
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
}

fn extract_title(markdown: &str) -> Option<String> {
    markdown
        .lines()
        .find_map(|line| line.strip_prefix("# ").map(|title| title.trim().to_owned()))
}

fn title_from_slug(slug: &str) -> String {
    slug.split('-')
        .map(|part| {
            let mut chars = part.chars();
            match chars.next() {
                Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
                None => String::new(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

fn render_markdown_with_toc(markdown: &str) -> (String, Vec<DocHeading>) {
    let options = Options::ENABLE_TABLES | Options::ENABLE_STRIKETHROUGH | Options::ENABLE_TASKLISTS;
    let parser = Parser::new_ext(markdown, options);

    let mut headings = Vec::new();
    let mut events: Vec<Event<'_>> = Vec::new();
    let mut active_heading_level: Option<HeadingLevel> = None;
    let mut active_heading_text = String::new();
    let mut heading_start_index: Option<usize> = None;

    for event in parser {
        match event {
            // Escape raw HTML so Markdown files can never inject executable scripts.
            Event::Html(raw) | Event::InlineHtml(raw) => {
                events.push(Event::Text(raw));
            }
            Event::Start(Tag::Link {
                link_type,
                dest_url,
                title,
                id,
            }) => {
                let rewritten = rewrite_doc_link(&dest_url);
                events.push(Event::Start(Tag::Link {
                    link_type,
                    dest_url: CowStr::from(rewritten),
                    title,
                    id,
                }));
            }
            Event::Start(Tag::Heading {
                level,
                id,
                classes,
                attrs,
            }) => {
                if matches!(level, HeadingLevel::H2 | HeadingLevel::H3) {
                    active_heading_level = Some(level);
                    active_heading_text.clear();
                    heading_start_index = Some(events.len());
                }
                events.push(Event::Start(Tag::Heading {
                    level,
                    id,
                    classes,
                    attrs,
                }));
            }
            Event::End(TagEnd::Heading(level)) => {
                if let (Some(active), Some(start_idx)) = (active_heading_level.take(), heading_start_index.take())
                    && active == level
                {
                    let anchor_id = slugify_heading(&active_heading_text);
                    if !anchor_id.is_empty() {
                        headings.push(DocHeading {
                            id: anchor_id.clone(),
                            level: match level {
                                HeadingLevel::H2 => 2,
                                HeadingLevel::H3 => 3,
                                _ => 1,
                            },
                            text: active_heading_text.trim().to_owned(),
                        });

                        if let Some(Event::Start(Tag::Heading { id, .. })) = events.get_mut(start_idx) {
                            *id = Some(CowStr::from(anchor_id));
                        }
                    }
                }
                events.push(Event::End(TagEnd::Heading(level)));
            }
            Event::Text(ref text) if active_heading_level.is_some() => {
                active_heading_text.push_str(text);
                events.push(event);
            }
            Event::Code(ref text) if active_heading_level.is_some() => {
                active_heading_text.push_str(text);
                events.push(event);
            }
            other => events.push(other),
        }
    }

    let mut html_out = String::new();
    html::push_html(&mut html_out, events.into_iter());
    (html_out, headings)
}

fn rewrite_doc_link(url: &str) -> String {
    if url.starts_with("http://") || url.starts_with("https://") || url.starts_with('#') || url.starts_with('/') {
        return url.to_owned();
    }

    let trimmed = url.strip_prefix("./").unwrap_or(url);
    if let Some(slug) = trimmed.strip_suffix(".md")
        && is_valid_slug(slug)
    {
        return if slug == "index" {
            "/docs".to_owned()
        } else {
            format!("/docs/{slug}")
        };
    }

    url.to_owned()
}

fn slugify_heading(text: &str) -> String {
    let mut slug = String::new();
    let mut prev_dash = false;

    for ch in text.chars() {
        if ch.is_ascii_alphanumeric() {
            slug.push(ch.to_ascii_lowercase());
            prev_dash = false;
        } else if !prev_dash && !slug.is_empty() {
            slug.push('-');
            prev_dash = true;
        }
    }

    slug.trim_end_matches('-').to_owned()
}
