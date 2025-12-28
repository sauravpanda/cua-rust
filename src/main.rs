use clap::Parser;
mod api_client;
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
    let img = screenshot::capture();
    let b64 = image_processing::encode_to_base64(img);

    print!("Base64 length: {}", b64.len());

    let response = api_client::send_screenshot(b64, args.task).await;

    println!("Gemini says: {}", response);
}
