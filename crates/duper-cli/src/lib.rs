use std::path::PathBuf;

use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(version)]
pub struct Cli {
    #[arg(long, default_value = ".")]
    pub root: PathBuf,

    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand)]
pub enum Commands {
    Greet {
        #[arg(short, long, help = "The name of the person")]
        name: String,
        
        #[arg(long, help = "Custom greeting message")]
        message: Option<String>,
    },
    Scan {
    },
}