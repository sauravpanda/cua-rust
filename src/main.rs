use clap::Parser;
mod actions;
mod agent;
mod api_client;
mod error;
mod executor;
mod image_processing;
mod screenshot;
#[derive(Parser)]
struct Args {
    #[arg(long)]
    task: String,

    #[arg(long, default_value = "10")]
    max_steps: u32,

    #[arg(long, default_value = "1000")]
    delay: u64,

    #[arg(long, default_value = "false")] // Boolean flag
    verbose: bool,

    #[arg(long, default_value = "false")]
    dry_run: bool,
}

#[tokio::main]
async fn main() {
    let args = Args::parse();
    println!("Message: {}", args.task);

    agent::run(
        args.task,
        args.max_steps,
        args.delay,
        args.verbose,
        args.dry_run,
    )
    .await;
}
