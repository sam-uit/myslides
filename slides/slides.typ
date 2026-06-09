// slides.typ — Presentation entry point
// Edit this file for each new presentation.
//
// Compile:  typst compile slides.typ --font-path fonts/
// Watch:    typst watch  slides.typ --font-path fonts/

#import "theme.typ": *

// ─── Metadata ─────────────────────────────────────────────────────────────────
#show: presentation.with(
  title: [BÁO CÁO ĐỒ ÁN],
  subtitle: [HỆ THỐNG QUẢN LÝ ĐẶT PHÒNG],
  author: [NHÓM 02],
  date: "Tháng 01, 2026",
  institution: [TRƯỜNG ĐẠI HỌC CÔNG NGHỆ THÔNG TIN],
  // To change the accent colour:
  // config-colors(
  //   primary: rgb("#005bac"),
  //   primary-light: rgb("#2171cc"),
  //   primary-lightest: rgb("#eef4fb"),
  // ),
)

// ─── Slides ───────────────────────────────────────────────────────────────────
#title-slide()

#include "content/outline.typ"

// = Section One
//
// == Slide Title
//
// Content goes here.
//
// #focus-slide[Xin Cảm Ơn!]
