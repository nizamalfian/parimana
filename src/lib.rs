mod commands;

pub use commands::{Cli, Commands};

use anyhow::Result;

pub fn run(cli: Cli) -> Result<()> {
    match cli.command {
        Commands::Convert { from, to, value } => {
            println!("from={from}, to={to}, value={value}");
        }
    }
    Ok(())
}
