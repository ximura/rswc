use clap::Parser;

#[derive(Parser)]
#[derive(Debug)]
#[command(name = "rswc")]
#[command(about = "Count lines, words, and bytes of input files", long_about = None)]
struct Args {
    #[arg(short='l', long="lines")]
    lines: bool,

    #[arg(short='w', long="words")]
    words: bool,

    #[arg(short='b', long="bytes")]
    bytes: bool,

    files: Vec<String>,
}

fn main() {
    let args= Args::parse();
    println!("{:?}", args);
}
