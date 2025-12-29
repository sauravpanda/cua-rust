use crate::actions;
use crate::api_client;
use crate::executor;
use crate::image_processing;
use crate::screenshot;
use std::fs;
use std::time::{SystemTime, UNIX_EPOCH};

pub async fn run(task: String, max_steps: u32, delay: u64, verbose: bool, dry_run: bool) {
    println!("Starting agent with task: {}", task);
    let timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs();
    let debug_dir = format!("debug_{}", timestamp);
    fs::create_dir_all(&debug_dir).unwrap();
    print!("Debug folder: {}", debug_dir);

    // Track action History
    let mut history: Vec<String> = Vec::new();

    for step in 1..=max_steps {
        println!("\n--- Step {} ---", step);

        let (img, logical_width, logical_height) = match screenshot::capture() {
            Ok(result) => result,
            Err(e) => {
                println!("Error capturing screenshot: {}", e);
                break;
            }
        };
        // Keep a copy of the original image for debugging
        let (b64, resized_img) =
            image_processing::encode_to_base64(img, logical_width, logical_height);

        let response = match api_client::send_screenshot(
            b64,
            task.clone(),
            &history,
            logical_width,
            logical_height,
        )
        .await
        {
            Ok(result) => result,
            Err(e) => {
                println!("Api Error: {}", e);
                break;
            }
        };
        if verbose {
            println!("DEBUG: Full Response: {}", response);
        }
        history.push(format!("Step {}: {}", step, response.trim()));
        let debug_path = format!("{}/step_{}.png", debug_dir, step);

        let action = match actions::parse_action(&response) {
            Some(a) => a,
            None => {
                println!("Failed to parse action from response");
                continue;
            }
        };

        if matches!(action, actions::Action::Done { .. }) {
            break;
        }

        let (click_x, click_y) = match &action {
            actions::Action::Click { x, y } => (Some(*x), Some(*y)),
            _ => (None, None),
        };

        image_processing::save_debug_image(&resized_img, &debug_path, click_x, click_y);

        if !dry_run {
            executor::execute(action);
        } else {
            println!("[DRY RUN] Would execute: {:?}", action);
        }

        std::thread::sleep(std::time::Duration::from_millis(delay));
    }

    println!("Agent finished (max steps reached)");
}
