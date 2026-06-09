// ═══════════════════════════════════════════════════════════════════════════════
// theme.typ — UIT Presentation Theme
// ═══════════════════════════════════════════════════════════════════════════════
//
// Self-contained presentation theme built on Touying.
// Professional · Clean · Humanist · Technology
//
// QUICK START
// ───────────
//   #import "theme.typ": *
//
//   #show: presentation.with(
//     title: [Your Title],
//     subtitle: [Your Subtitle],
//     author: [Your Name],
//     date: "Month YYYY",
//     institution: [Your Institution],
//   )
//
//   #title-slide()
//   // ... your slides
//
// COMPILE
// ───────
//   typst compile slides.typ --font-path fonts/
//
// COLORS — Default is UIT navy. Override via extra config-colors() arg:
//   #show: presentation.with(..., config-colors(primary: rgb("#005bac")))
//
// ═══════════════════════════════════════════════════════════════════════════════

#import "@preview/touying:0.6.1": *

// ─── Fonts ────────────────────────────────────────────────────────────────────
// Bundled in fonts/. Compile with: typst compile slides.typ --font-path fonts/
// Heading: Tex Gyre Adventor (geometric sans, TeX-classic feel)
// Body:    CMU Serif (Computer Modern — clean academic serif)
// Code:    Google Sans Code (humanist monospace)
#let heading-font = "Tex Gyre Adventor"
#let body-font    = "CMU Serif"
#let code-font    = "Google Sans Code"

// ─── Slide ────────────────────────────────────────────────────────────────────
// Standard content slide with coloured header bar and page counter footer.
#let slide(
  config: (:),
  repeat: auto,
  setting: body => body,
  composer: auto,
  ..bodies,
) = touying-slide-wrapper(self => {
  let header(self) = {
    // Full-width primary colour bar
    place(
      center + top,
      dy: .5em,
      rect(
        width: 100%,
        height: 1.8em,
        fill: self.colors.primary,
        align(
          left + horizon,
          h(1.5em) + text(
            fill: white,
            font: heading-font,
            upper(utils.call-or-display(self, self.store.header)),
          ),
        ),
      ),
    )
    // Diagonal white slash that breaks the bar into two colour zones
    place(left + top, line(
      start: (70%, 0%),
      end: (67%, 100%),
      stroke: .5em + white,
    ))
  }
  let footer(self) = {
    set text(size: 0.8em)
    place(right, dx: -5%, utils.call-or-display(
      self,
      utils.call-or-display(self, self.store.footer),
    ))
  }
  let self = utils.merge-dicts(
    self,
    config-page(header: header, footer: footer),
  )
  touying-slide(
    self: self,
    config: config,
    repeat: repeat,
    setting: setting,
    composer: composer,
    ..bodies,
  )
})

// ─── Title Slide ──────────────────────────────────────────────────────────────
// Opening slide with the decorative diamond background.
#let title-slide(config: (:), ..args) = touying-slide-wrapper(self => {
  self = utils.merge-dicts(
    self,
    config,
    config-common(freeze-slide-counter: true),
    config-page(
      background: utils.call-or-display(self, self.store.background),
      margin: (x: 0em, top: 30%, bottom: 0%),
    ),
  )
  let info = self.info + args.named()
  let body = {
    set align(center)
    stack(
      spacing: 3em,
      if info.title != none {
        text(
          size: 50pt,
          weight: "bold",
          font: heading-font,
          fill: self.colors.primary,
          info.title,
        )
      },
      if info.subtitle != none {
        text(
          size: 40pt,
          weight: "bold",
          font: heading-font,
          fill: self.colors.primary,
          info.subtitle,
        )
      },
      if info.author != none {
        text(
          fill: self.colors.primary-light,
          size: 28pt,
          weight: "regular",
          info.author,
        )
      },
      if info.date != none {
        text(
          fill: self.colors.primary-light,
          size: 20pt,
          weight: "regular",
          utils.display-info-date(self),
        )
      },
    )
  }
  touying-slide(self: self, body)
})

// ─── Outline Slide ────────────────────────────────────────────────────────────
// Two-column layout: "CONTENTS" label on the left, TOC entries on the right.
#let outline-slide(config: (:), leading: 50pt) = touying-slide-wrapper(self => {
  set text(size: 30pt, fill: self.colors.primary)
  set par(leading: leading)

  let body = {
    grid(
      columns: (1fr, 1fr),
      rows: 1fr,
      align(
        center + horizon,
        {
          set par(leading: 20pt)
          context {
            if text.lang == "zh" {
              text(
                size: 80pt,
                weight: "bold",
                [#text(size: 36pt)[CONTENTS]\ 目录],
              )
            } else {
              text(size: 48pt, weight: "bold", [CONTENTS])
            }
          }
        },
      ),
      align(
        left + horizon,
        {
          set par(leading: leading)
          set text(weight: "bold")
          components.custom-progressive-outline(
            level: none,
            depth: 1,
            numbered: (true,),
          )
        },
      ),
    )
  }
  self = utils.merge-dicts(
    self,
    config-common(freeze-slide-counter: true),
    config-page(
      background: utils.call-or-display(self, self.store.background),
      margin: 0em,
    ),
  )
  touying-slide(self: self, config: config, body)
})

// ─── New Section Slide ────────────────────────────────────────────────────────
// Auto-triggered when a new = heading is encountered.
// Shows the section number large + section title beneath.
#let new-section-slide(config: (:), level: 1, body) = touying-slide-wrapper(
  self => {
    let slide-body = {
      stack(
        dir: ttb,
        spacing: 12%,
        align(
          center,
          text(
            fill: self.colors.primary,
            size: 166pt,
            font: heading-font,
            utils.display-current-heading-number(level: level),
          ),
        ),
        align(
          center,
          text(
            fill: self.colors.primary,
            size: 60pt,
            weight: "bold",
            font: heading-font,
            utils.display-current-heading(level: level, numbered: false),
          ),
        ),
      )
      body
    }
    self = utils.merge-dicts(
      self,
      config-page(
        margin: (left: 0%, right: 0%, top: 20%, bottom: 0%),
        background: utils.call-or-display(self, self.store.background),
      ),
    )
    touying-slide(self: self, config: config, slide-body)
  },
)

// ─── Focus Slide ──────────────────────────────────────────────────────────────
// Full-screen primary colour slide for emphasis moments.
// Example: #focus-slide[Xin Cảm Ơn!]
#let focus-slide(config: (:), body) = touying-slide-wrapper(self => {
  self = utils.merge-dicts(
    self,
    config-common(freeze-slide-counter: true),
    config-page(fill: self.colors.primary, margin: 2em),
  )
  set text(fill: self.colors.neutral-lightest, size: 2em, weight: "bold")
  touying-slide(self: self, config: config, align(horizon + center, body))
})

// ─── Aqua Theme (core engine) ─────────────────────────────────────────────────
// Low-level Touying wiring. Prefer using `presentation` below.
#let aqua-theme(
  aspect-ratio: "16-9",
  header: self => utils.display-current-heading(depth: self.slide-level),
  footer: context utils.slide-counter.display(),
  ..args,
  body,
) = {
  set text(size: 20pt)
  set heading(numbering: "1.1")
  show heading.where(level: 1): set heading(numbering: "01")

  show: touying-slides.with(
    config-page(
      paper: "presentation-" + aspect-ratio,
      margin: (x: 2em, top: 3.5em, bottom: 2em),
    ),
    config-common(
      slide-fn: slide,
      new-section-slide-fn: new-section-slide,
    ),
    config-methods(
      init: (self: none, body) => {
        show heading: set text(fill: self.colors.primary-light)
        body
      },
      alert: utils.alert-with-primary-color,
    ),
    // Default palette — UIT navy
    config-colors(
      primary: rgb("#003F88"),
      primary-light: rgb("#2159A5"),
      primary-lightest: rgb("#F2F4F8"),
      neutral-lightest: rgb("#FFFFFF"),
    ),
    config-store(
      align: align,
      header: header,
      footer: footer,
      // Decorative background: diamond shape + corner circles (title/section slides)
      background: self => {
        let page-width = if self.page.paper == "presentation-16-9" {
          841.89pt
        } else {
          793.7pt
        }
        let r = if self.at("show-notes-on-second-screen", default: none) == none {
          1.0
        } else {
          0.5
        }
        let bias1 = -page-width * (1 - r)
        let bias2 = -page-width * 2 * (1 - r)

        // Corner circles — top-left
        place(left + top, dx: -15pt, dy: -26pt, circle(radius: 40pt, fill: self.colors.primary))
        place(left + top, dx: 65pt, dy: 12pt, circle(radius: 21pt, fill: self.colors.primary))
        place(left + top, dx: r * 3%, dy: 15%, circle(radius: 13pt, fill: self.colors.primary))
        place(left + top, dx: r * 2.5%, dy: 27%, circle(radius: 8pt, fill: self.colors.primary))

        // Corner circles — bottom-right
        place(right + bottom, dx: 15pt + bias2, dy: 26pt, circle(radius: 40pt, fill: self.colors.primary))
        place(right + bottom, dx: -65pt + bias2, dy: -12pt, circle(radius: 21pt, fill: self.colors.primary))
        place(right + bottom, dx: r * -3% + bias2, dy: -15%, circle(radius: 13pt, fill: self.colors.primary))
        place(right + bottom, dx: r * -2.5% + bias2, dy: -27%, circle(radius: 8pt, fill: self.colors.primary))

        // Diamond / graduation-cap motif
        place(center + horizon, dx: bias1, polygon(
          fill: self.colors.primary-lightest,
          (35% * page-width, -17%),
          (70% * page-width, 10%),
          (35% * page-width, 30%),
          (0% * page-width, 10%),
        ))
        place(center + horizon, dy: 7%, dx: bias1, ellipse(
          fill: white,
          width: r * 45%,
          height: 120pt,
        ))
        place(center + horizon, dy: 5%, dx: bias1, ellipse(
          fill: self.colors.primary-lightest,
          width: r * 40%,
          height: 80pt,
        ))
        place(center + horizon, dy: 12%, dx: bias1, rect(
          fill: self.colors.primary-lightest,
          width: r * 40%,
          height: 60pt,
        ))
        place(center + horizon, dy: 20%, dx: bias1, ellipse(
          fill: white,
          width: r * 40%,
          height: 70pt,
        ))
        place(center + horizon, dx: r * 28% + bias1, dy: -6%, circle(
          radius: 13pt,
          fill: white,
        ))
      },
    ),
    ..args,
  )

  body
}

// ─── Presentation ─────────────────────────────────────────────────────────────
// High-level entry point. Sets up the theme + all UIT style rules in one call.
//
// Parameters
//   title, subtitle, author, date, institution — slide metadata
//   ..args — forwarded to aqua-theme (use to pass config-colors, config-info, …)
//
// Example
//   #show: presentation.with(
//     title: [Hệ Thống Quản Lý Đặt Phòng],
//     author: [Nhóm 02],
//     date: "Tháng 01, 2026",
//     institution: [Trường Đại Học Công Nghệ Thông Tin],
//   )
#let presentation(
  title: none,
  subtitle: none,
  author: none,
  date: none,
  institution: none,
  ..args,
  body,
) = {
  // Wire up the Touying engine with slide metadata
  show: aqua-theme.with(
    config-info(
      title: title,
      subtitle: subtitle,
      author: author,
      date: date,
      institution: institution,
    ),
    ..args, // caller can pass config-colors(...), config-info(...) overrides, etc.
  )

  // Body text: CMU Serif, 20 pt
  set text(font: body-font, size: 20pt)

  // ── Code blocks — numbered lines, rounded corners ──────────────────────────
  show raw.where(block: true): it => align(start)[
    #block(
      radius: 8pt,
      fill: luma(240),
      inset: 0pt,
      stroke: none,
      breakable: false,
      width: 100%,
      clip: true,
    )[
      #text(font: code-font, size: 1em)[
        #grid(
          columns: (auto, 1fr),
          inset: (x, _y) => {
            let v = 1em
            let inner = 0.5em
            let outer = 1.5em
            if x == 0 {
              (top: v, bottom: v, left: outer, right: inner)
            } else {
              (top: v, bottom: v, left: inner, right: outer)
            }
          },
          stroke: (x, _y) => if x == 0 { (right: 1pt + luma(200)) } else { none },
          align: (right, left),
          // Line numbers
          align(right, text(fill: luma(150))[
            #for i in range(1, it.text.split("\n").len() + 1) [#i \ ]
          ]),
          // Code
          it,
        )
      ]
    ]
  ]

  // ── Lists — small pink ring marker ─────────────────────────────────────────
  set list(
    marker: move(dy: 0.25em, box(circle(radius: 0.2em, stroke: 0.2pt + rgb("#b51d69")))),
    indent: 0.5em,
  )

  // ── Heading level 3 — smallcaps with bottom rule ───────────────────────────
  // Falls back to heading-font if Montserrat is not installed.
  show heading.where(level: 3): it => [
    #set align(left)
    #set text(font: ("Montserrat", heading-font), size: 18pt, weight: "regular")
    #block(
      stroke: (bottom: 0.5pt + luma(150)),
      inset: (bottom: 0.5em),
      below: 0.8em,
    )[
      #smallcaps[#it.body]
    ]
  ]

  body
}
