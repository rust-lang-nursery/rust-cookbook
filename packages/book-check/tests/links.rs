//! Every `{{#include}}` reaches a file that exists, and every reference link has a definition.
//! mdBook reports neither as a failure: it logs an error, leaves the directive or the brackets in
//! the page as text, and still exits successfully.

use book_check::markdown::{expand, markdown_files, options};
use book_check::{assert_no_problems, project_root};
use pulldown_cmark::Parser;
use std::fs;

#[test]
fn every_include_reaches_a_file_and_anchor_that_exist() {
    let src = project_root().join("src");
    let mut pages = Vec::new();
    markdown_files(&src, &mut pages);
    pages.sort();
    let mut problems = Vec::new();
    for page in pages {
        let shown = page.strip_prefix(project_root()).unwrap().display();
        for (n, line) in fs::read_to_string(&page).unwrap().lines().enumerate() {
            let Some(target) = directive(line) else {
                continue;
            };
            // `file`, `file:anchor`, `file::end` or `file:start:end`.
            let (file, selector) = target.split_once(':').unwrap_or((target, ""));
            let path = page.parent().unwrap().join(file);
            let Ok(text) = fs::read_to_string(&path) else {
                problems.push(format!(
                    "{shown}:{}: includes {file}, which does not exist",
                    n + 1
                ));
                continue;
            };
            let is_anchor = !selector.is_empty()
                && !selector.starts_with(|c: char| c.is_ascii_digit() || c == ':');
            if is_anchor && !text.contains(&format!("ANCHOR: {selector}")) {
                problems.push(format!(
                    "{shown}:{}: {file} has no `ANCHOR: {selector}`",
                    n + 1
                ));
            }
        }
    }
    assert_no_problems(&problems);
}

#[test]
fn every_reference_link_has_a_definition() {
    let root = project_root();
    let summary = fs::read_to_string(root.join("src/SUMMARY.md")).unwrap();
    let mut problems = Vec::new();
    for page in summary
        .split("](")
        .skip(1)
        .filter_map(|rest| rest.split_once(')'))
        .map(|(page, _)| page)
    {
        let markdown = expand(&root.join("src").join(page));
        let mut broken = Vec::new();
        let callback = |link: pulldown_cmark::BrokenLink| {
            broken.push(link.reference.to_string());
            None
        };
        Parser::new_with_broken_link_callback(&markdown, options(), Some(callback)).for_each(drop);
        broken.sort();
        broken.dedup();
        for reference in broken {
            problems.push(format!("src/{page}: [{reference}] has no link definition"));
        }
    }
    assert_no_problems(&problems);
}

/// The target of an `{{#include ...}}` or `{{#rustdoc_include ...}}` line.
fn directive(line: &str) -> Option<&str> {
    let line = line.trim();
    let rest = line
        .strip_prefix("{{#include ")
        .or_else(|| line.strip_prefix("{{#rustdoc_include "))?;
    Some(rest.strip_suffix("}}")?.trim())
}
