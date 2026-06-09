use std::{
    fs,
    path::{Path, PathBuf},
};

use anyhow::{bail, Context, Result};
use colored::Colorize;

use crate::{
    cli::NewArgs,
    embed::{self, EmbeddedFont},
    templates,
};

// ─── Public API ───────────────────────────────────────────────────────────────

/// Scaffold a new presentation on disk from the `new` CLI args.
pub fn run(args: NewArgs) -> Result<()> {
    let target = resolve_target(&args.name);

    let theme = embed::theme_by_name(&args.theme).with_context(|| {
        format!(
            "Unknown theme '{}'. Available: {}",
            args.theme,
            embed::available_themes().join(", ")
        )
    })?;

    // Guard: don't clobber an existing directory unless --force
    if target.exists() && !args.force {
        bail!(
            "Directory '{}' already exists. Use --force to overwrite.",
            target.display()
        );
    }

    // Create directory tree
    let fonts_dir = target.join("fonts");
    let content_dir = target.join("content");
    fs::create_dir_all(&fonts_dir).context("creating fonts/")?;
    fs::create_dir_all(&content_dir).context("creating content/")?;
    println!("{} {}", "✓".green().bold(), format!("Created {}/", target.display()).dimmed());

    // theme.typ
    write_text(&target.join("theme.typ"), theme.theme_typ)?;

    // slides.typ (generated from user inputs)
    let slides = templates::slides_typ(&args.title, &args.author, &args.date, &args.institution);
    write_text(&target.join("slides.typ"), &slides)?;

    // content/outline.typ
    write_text(&content_dir.join("outline.typ"), templates::outline_typ())?;

    // fonts/
    write_fonts(&fonts_dir, embed::FONTS)?;

    // Done — print next steps
    print_success(&target, &args.title);
    Ok(())
}

/// Write scaffold files into an existing directory (used by the server).
pub fn scaffold_into(
    target: &Path,
    theme_name: &str,
    title: &str,
    author: &str,
    date: &str,
    institution: &str,
) -> Result<()> {
    let theme = embed::theme_by_name(theme_name).with_context(|| {
        format!(
            "Unknown theme '{}'. Available: {}",
            theme_name,
            embed::available_themes().join(", ")
        )
    })?;

    let fonts_dir = target.join("fonts");
    let content_dir = target.join("content");
    fs::create_dir_all(&fonts_dir)?;
    fs::create_dir_all(&content_dir)?;

    write_text(&target.join("theme.typ"), theme.theme_typ)?;
    let slides = templates::slides_typ(title, author, date, institution);
    write_text(&target.join("slides.typ"), &slides)?;
    write_text(&content_dir.join("outline.typ"), templates::outline_typ())?;
    write_fonts(&fonts_dir, embed::FONTS)?;

    Ok(())
}

// ─── Helpers ──────────────────────────────────────────────────────────────────

fn resolve_target(name: &Option<String>) -> PathBuf {
    match name {
        Some(n) => PathBuf::from(n),
        None => PathBuf::from("."),
    }
}

fn write_text(path: &Path, content: &str) -> Result<()> {
    fs::write(path, content)
        .with_context(|| format!("writing {}", path.display()))?;
    println!("  {} {}", "↳".cyan(), path.display().to_string().dimmed());
    Ok(())
}

fn write_fonts(fonts_dir: &Path, fonts: &[EmbeddedFont]) -> Result<()> {
    let mut total_bytes: usize = 0;
    for font in fonts {
        let dest = fonts_dir.join(font.filename);
        fs::write(&dest, font.data)
            .with_context(|| format!("writing font {}", font.filename))?;
        total_bytes += font.data.len();
    }
    println!(
        "  {} fonts/ ({} files, {:.1} MB)",
        "↳".cyan(),
        fonts.len(),
        total_bytes as f64 / 1_048_576.0
    );
    Ok(())
}

fn print_success(target: &Path, title: &str) {
    let dir = if target == Path::new(".") {
        ".".to_string()
    } else {
        target.display().to_string()
    };

    println!();
    println!("{}", format!("🎯  \"{}\" is ready!", title).bold());
    println!();
    println!("  {}", "Next steps:".dimmed());
    if dir != "." {
        println!("    cd {dir}");
    }
    println!("    typst watch slides.typ --font-path fonts/");
    println!();
}
