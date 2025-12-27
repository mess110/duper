use clap::Parser;
use duper_cli::{Cli, Commands};
use log::{info, debug};

use scanner::scan;
use simple_logger::SimpleLogger;

fn main() {
    dotenvy::dotenv().ok();

    SimpleLogger::new()
        .with_level(log::LevelFilter::Info)
        .init()
        .unwrap();

    let args = Cli::parse();

    debug!("root: {:?}", args.root);

    match args.command {
        Commands::Greet{ name, message} => {
            let greeting = message.as_deref().unwrap_or("hello");
            info!("{} {}", greeting, name);
        },
        Commands::Scan{} => {
            scan()
        }
    }
}