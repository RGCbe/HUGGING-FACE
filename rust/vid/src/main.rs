use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "vid", about = "Video tools for the owner's channels")]
struct Cli {
    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    /// Print the version and the source tree it was built from
    Version {
        /// Print only the git tree id of rust/
        #[arg(long)]
        tree: bool,
    },
}

const TREE: &str = env!("VID_SOURCE_TREE");

fn main() {
    match Cli::parse().cmd {
        Cmd::Version { tree: true } => println!("{TREE}"),
        Cmd::Version { tree: false } => println!("vid {} (tree {TREE})", env!("CARGO_PKG_VERSION")),
    }
}
