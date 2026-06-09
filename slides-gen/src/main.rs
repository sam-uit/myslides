mod cli;
mod embed;
mod scaffold;
mod server;
mod templates;

use anyhow::Result;
use clap::Parser;

#[tokio::main]
async fn main() -> Result<()> {
    let cli = cli::Cli::parse();

    match cli.command {
        cli::Commands::New(args) => scaffold::run(args)?,
        cli::Commands::Serve(args) => server::run(args).await?,
    }

    Ok(())
}
