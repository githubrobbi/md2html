// SPDX-License-Identifier: MIT OR Apache-2.0
// Copyright (c) 2026 Sky, LLC

//! Headings their author keeps out of the outline.
//!
//! The Visual Studio Code extension Markdown All in One leaves a heading
//! out of the table of contents it writes when `<!-- omit in toc -->` (or
//! `<!-- omit from toc -->`) ends the heading's line or stands alone on
//! the line right above it. md2html's outline reads the same two comments
//! in the same two places, letter for letter, so a document says once
//! which headings are listed. The heading itself stays where it is, with
//! the anchor GitHub gives it, and the search still finds it.

use super::{article, index, page};

/// The outline of a page: its `<nav class="toc">`, tags included.
///
/// # Panics
///
/// When `html` has no outline or the outline is not closed.
fn outline(html: &str) -> &str {
    let (_, opened) = html.split_once("<nav class=\"toc\"").expect("an outline");
    let (nav, _) = opened.split_once("</nav>").expect("the outline closed");
    nav
}

/// A heading that ends in the comment is not listed, and is still there.
///
/// # Panics
///
/// When the marked section is in the outline, when its neighbours are not,
/// when it is missing from the article or has another anchor than GitHub's,
/// when the search no longer finds it, or when the comment is shown.
#[test]
fn a_heading_that_ends_in_the_comment_is_not_listed() {
    let html = page(
        "# T\n\nLead.\n\n## One\n\n### Kept\n\nA.\n\n### Aside <!-- omit in toc -->\n\nPelicans.\n\n### After\n\nB.\n",
    );
    let nav = outline(&html);
    assert!(nav.contains("<a href=\"#kept\">Kept</a>"), "{nav}");
    assert!(nav.contains("<a href=\"#after\">After</a>"), "{nav}");
    assert!(!nav.contains("Aside"), "{nav}");
    let art = article(&html);
    assert!(
        art.contains("<h3 id=\"aside-\">Aside<a class=\"anchor\""),
        "{art}"
    );
    assert!(!art.contains("omit in toc"), "{art}");
    let index = index(&html);
    assert!(index.contains("\"id\":\"aside-\""), "{index}");
    assert!(index.contains("Pelicans"), "{index}");
}

/// Both spellings are read, on an underlined heading and before `{#id}`.
///
/// # Panics
///
/// When a heading marked with the newer spelling, an underlined heading
/// that ends in the comment, or a heading with the comment before its
/// `{#id}` is listed, or when the unmarked chapter is not.
#[test]
fn both_spellings_are_read_on_every_kind_of_heading() {
    let html = page(
        "# T\n\n## Newer <!-- omit from toc -->\n\nA.\n\nUnderlined <!-- omit in toc -->\n---\n\nB.\n\n## Named <!-- omit in toc --> {#named}\n\nC.\n\n## Listed\n\nD.\n",
    );
    let nav = outline(&html);
    assert!(nav.contains("<a href=\"#listed\">Listed</a>"), "{nav}");
    for left_out in ["Newer", "Underlined", "Named"] {
        assert!(!nav.contains(left_out), "{left_out}: {nav}");
    }
    assert!(article(&html).contains("<h2 id=\"named\">Named<a class=\"anchor\""));
}

/// The comment alone on the line right above a heading does the same.
///
/// # Panics
///
/// When the heading under the comment is listed, when a heading with a
/// blank line between it and the comment is not, or when the comment is
/// shown.
#[test]
fn the_comment_on_the_line_above_does_the_same() {
    let html = page(
        "# T\n\n<!-- omit in toc -->\n## Under\n\nA.\n\n<!-- omit from toc -->\n\n## Apart\n\nB.\n",
    );
    let nav = outline(&html);
    assert!(!nav.contains("Under"), "{nav}");
    assert!(nav.contains("<a href=\"#apart\">Apart</a>"), "{nav}");
    assert!(!article(&html).contains("omit"), "the comment is not shown");
}

/// A chapter left out takes its sections with it; the next chapter is
/// listed again.
///
/// # Panics
///
/// When a section of the chapter left out is listed (it would stand under
/// the chapter before, which it is no part of), when the chapter after it
/// or that chapter's section is not listed, or when the outline's lists do
/// not close.
#[test]
fn a_chapter_left_out_takes_its_sections_with_it() {
    let html = page(
        "# T\n\n## One\n\n### In one\n\nA.\n\n## Hidden <!-- omit in toc -->\n\n### In hidden\n\nB.\n\n## Three\n\n### In three\n\nC.\n",
    );
    let nav = outline(&html);
    assert!(
        nav.ends_with(
            "<ol><li><a href=\"#one\">One</a><ol class=\"sub\"><li><a href=\"#in-one\">In one</a></li></ol></li>\
             <li><a href=\"#three\">Three</a><ol class=\"sub\"><li><a href=\"#in-three\">In three</a></li></ol></li></ol>"
        ),
        "{nav}"
    );
    let index = index(&html);
    assert!(index.contains("\"id\":\"in-hidden\""), "{index}");
}

/// Only the two comments, letter for letter, at the end of the line.
///
/// # Panics
///
/// When a heading is left out for a comment in other letters, another
/// comment, the comment in the middle of the line, or the comment written
/// as code.
#[test]
fn only_the_comment_as_the_editor_reads_it_counts() {
    let html = page(
        "# T\n\n## Capitals <!-- Omit in TOC -->\n\n## Other <!-- hidden -->\n\n## Middle <!-- omit in toc --> word\n\n## Code `<!-- omit in toc -->`\n\n## Spaced <!--omit in toc-->\n",
    );
    let nav = outline(&html);
    for listed in ["Capitals", "Other", "Middle", "Code", "Spaced"] {
        assert!(nav.contains(listed), "{listed}: {nav}");
    }
}

/// A title that ends in the comment has no space left at its end.
///
/// # Panics
///
/// When the page's title, its first heading or the search's first section
/// ends in the space that stood before the comment.
#[test]
fn a_title_that_ends_in_the_comment_ends_in_its_last_word() {
    let html = page("# The title <!-- omit in toc -->\n\nLead.\n\n## One\n\nA.\n");
    assert!(
        html.contains("<title>The title</title>"),
        "the page's title"
    );
    assert!(html.contains("<h1>The title</h1>"), "the first heading");
    let index = index(&html);
    assert!(index.contains("\"t\":\"The title\""), "{index}");
}

/// A page whose every chapter is left out shows no outline.
///
/// # Panics
///
/// When the page shows an outline with nothing in it.
#[test]
fn a_page_with_every_chapter_left_out_shows_no_outline() {
    let html = page("# T\n\n## One <!-- omit in toc -->\n\nA.\n\n### Two\n\nB.\n");
    assert!(
        html.contains("class=\"no-toc\""),
        "an empty outline is not shown"
    );
}
