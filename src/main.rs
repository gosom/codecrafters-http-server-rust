mod http;
use clap::Parser;

#[derive(Parser)]
struct Cli {
    #[arg(long, default_value = "/tmp")]
    directory: std::path::PathBuf,
}

fn main() -> std::io::Result<()> {
    let args = Cli::parse();

    if !args.directory.try_exists()? {
        eprintln!("directory does not exist");
        std::process::exit(1);
    }

    if !args.directory.is_dir() {
        eprintln!("path is not a directory");
        std::process::exit(1);
    }

    http::server::start("127.0.1:4221", args.directory);

    Ok(())
}
