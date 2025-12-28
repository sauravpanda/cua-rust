use crate::actions;
use crate::api_client;
use crate::executor;
use crate::image_processing;
use crate::screenshot;

pub async fn run(task: String, max_steps: u32) {
    println!("Starting agent with task: {}", task);

    for step in 1..=max_steps {
        println!("\n--- Step {} ---", step);

        let img = screenshot::capture();
        let (b64, orig_width, orig_height, new_width, new_height) =
            image_processing::encode_to_base64(img);

        let response = api_client::send_screenshot(b64, task.clone()).await;
        println!("Gemini says: {}", response);

        let action = actions::parse_action(&response).unwrap();

        if matches!(action, actions::Action::Done { .. }) {
            break;
        }

        executor::execute(action, orig_width, orig_height, new_width, new_height);

        std::thread::sleep(std::time::Duration::from_millis(500));
    }

    println!("Agent finished (max steps reached)");
}
