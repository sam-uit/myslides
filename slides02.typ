// slides02.typ — Working presentation (IE103 · Nhóm 02)
// Compile:  typst compile slides02.typ --font-path fonts/

#import "theme.typ": *

#show: presentation.with(
  title: [BÁO CÁO ĐỒ ÁN],
  subtitle: [HỆ THỐNG QUẢN LÝ ĐẶT PHÒNG],
  author: [NHÓM 02],
  date: "Tháng 01, 2026",
  institution: [TRƯỜNG ĐẠI HỌC CÔNG NGHỆ THÔNG TIN],
)

// ─── Slides ───────────────────────────────────────────────────────────────────
#title-slide()

#include "content/outline.typ"

== Cảm Ơn

#slide(self => [
  #align(center + horizon)[
    #set text(size: 3em, weight: "bold", fill: self.colors.primary)
    Xin Cảm Ơn!
  ]
])
