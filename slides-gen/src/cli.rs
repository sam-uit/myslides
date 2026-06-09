use clap::{Args, Parser, Subcommand};

#[derive(Parser)]
#[command(
    name    = "myslides",
    version = env!("CARGO_PKG_VERSION"),
    about   = "Scaffold a new Typst presentation in seconds.",
    long_about = "\
Scaffold a self-contained Typst presentation using the bundled theme.

EXAMPLES
  myslides new nextday
  myslides new --theme aqua --title \"ZStack Interview\" --author \"Sam Dinh\"
  myslides new                        # scaffold into current directory
  myslides serve --port 8080          # Cloud Run HTTP mode"
)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand)]
pub enum Commands {
    /// Create a new presentation folder
    New(NewArgs),
    /// Start the HTTP scaffold server (Cloud Run mode)
    Serve(ServeArgs),
}

#[derive(Args, Clone)]
pub struct NewArgs {
    /// Output folder name.
    /// Omit to scaffold into the current directory.
    pub name: Option<String>,

    /// Theme to use [default: aqua]
    #[arg(long, default_value = "aqua")]
    pub theme: String,

    /// Presentation title
    #[arg(long, default_value = "New Presentation")]
    pub title: String,

    /// Author / group name
    #[arg(long, default_value = "")]
    pub author: String,

    /// Date string (e.g. "June 2026")
    #[arg(long, default_value = "")]
    pub date: String,

    /// Institution / company name
    #[arg(long, default_value = "")]
    pub institution: String,

    /// Overwrite if the target directory already exists
    #[arg(long, default_value_t = false)]
    pub force: bool,
}

#[derive(Args)]
pub struct ServeArgs {
    /// Port to listen on [env: PORT]
    #[arg(long, env = "PORT", default_value = "8080")]
    pub port: u16,
}
