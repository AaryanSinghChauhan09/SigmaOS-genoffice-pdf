#![forbid(unsafe_code)]
use clap::{Parser, Subcommand};
#[derive(Parser)]
#[command(name = "genoffice-pdf", about = "SigmaOS GenOffice PDF editor")]
struct Cli { #[command(subcommand)] cmd: Commands }
#[derive(Subcommand)]
enum Commands { List, Status }
fn main() {
    let cli = Cli::parse();
    match cli.cmd {
        Commands::List   => println!("genoffice-pdf: no entries configured."),
        Commands::Status => println!("genoffice-pdf: ready."),
    }
}
