use clap::Parser;
mod screenshot;

#[derive(Parser)]
struct Args {
    #[arg(long)]
    task: String,
}

fn main() {
    let args = Args::parse();
    println!("Message: {}", args.task);
    screenshot::capture_and_save_screenshots();
}
