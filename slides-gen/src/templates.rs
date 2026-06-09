// Generated file contents for each new presentation.

/// slides.typ — the presentation entry point.
/// Placeholders are substituted with the user's inputs.
pub fn slides_typ(title: &str, author: &str, date: &str, institution: &str) -> String {
    // Render non-empty optional fields; omit lines that would be blank.
    let author_line = if author.is_empty() {
        "  // author: [],".to_string()
    } else {
        format!("  author: [{}],", author)
    };

    let date_line = if date.is_empty() {
        "  // date: \"\",".to_string()
    } else {
        format!("  date: \"{}\",", date)
    };

    let institution_line = if institution.is_empty() {
        "  // institution: [],".to_string()
    } else {
        format!("  institution: [{}],", institution)
    };

    format!(
        r##"// slides.typ — {title}
// Compile:  typst compile slides.typ --font-path fonts/
// Watch:    typst watch  slides.typ --font-path fonts/

#import "theme.typ": *

#show: presentation.with(
  title: [{title}],
{author_line}
{date_line}
{institution_line}
  // Override accent colour:
  // config-colors(
  //   primary: rgb("#005bac"),
  //   primary-light: rgb("#2171cc"),
  // ),
)

// ─── Slides ───────────────────────────────────────────────────────────────────
#title-slide()

#include "content/outline.typ"

// #focus-slide[Thank You!]
"##
    )
}

/// content/outline.typ — minimal starter content.
pub fn outline_typ() -> &'static str {
    r#"// content/outline.typ — Your slides content.
//
// Heading levels:
//   =   Section title  →  auto section-divider slide
//   ==  Slide title    →  standard slide (title in header bar)
//   === Sub-heading    →  styled rule inside a slide

= Introduction

== Overview

Your content here.

// Two-column layout example:
// #slide(composer: (1fr, 1fr))[
//   Left column
// ][
//   Right column
// ]

// Focus / thank-you slide:
// #focus-slide[Thank You!]
"#
}
