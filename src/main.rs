use clap::Parser;

#[derive(Parser)]
struct Args {
    #[arg(long)]
    task: String,
}

fn main() {
    let args = Args::parse();
    println!("Message: {}", args.task);
}
