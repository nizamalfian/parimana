use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(
    name = "parimana",
    version = "1.0",
    about = "CLI converter: unit of temperature and length"
)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand)]
pub enum Commands {
    /// Convert value from one unit to another unit
    Convert {
        /// Origin unit
        #[arg(long)]
        from: String,

        /// Target unit
        #[arg(long)]
        to: String,

        /// Value to be converted
        #[arg(long, allow_negative_numbers = true)]
        value: f64,
    },
    List,
    History,
}
