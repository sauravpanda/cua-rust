use clap::Parser;
mod actions;
mod agent;
mod api_client;
mod executor;
mod image_processing;
mod screenshot;

#[derive(Parser)]
struct Args {
    #[arg(long)]
    task: String,
}

#[tokio::main]
async fn main() {
    let args = Args::parse();
    println!("Message: {}", args.task);

    agent::run(args.task, 10).await;
}
