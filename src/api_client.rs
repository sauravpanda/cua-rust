use serde::{Deserialize, Serialize};

#[derive(Serialize)]
struct InlineData {
    #[serde(rename = "mimeType")]
    mime_type: String,
    data: String,
}

#[derive(Serialize)]
struct Part {
    #[serde(skip_serializing_if = "Option::is_none")]
    text: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(rename = "inlineData")]
    inline_data: Option<InlineData>,
}

#[derive(Serialize)]
struct Content {
    parts: Vec<Part>,
}

#[derive(Serialize)]
struct Request {
    contents: Vec<Content>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Response {
    candidates: Vec<Candidate>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Candidate {
    content: ContentResponse,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ContentResponse {
    parts: Vec<PartResponse>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct PartResponse {
    text: String,
}

pub async fn send_screenshot(based64_img: String, task: String) -> String {
    let prompt = format!(
        r#"You are a computer control agent. You look at screenshots and decide what action to take. Once the task is done, return the done output.

          TASK: {}

          Look at the screen and respond with exactly ONE action in this format:
          ACTION: click <x> <y>
          ACTION: type <text>
          ACTION: scroll <up|down> <pixels>
          ACTION: done <message>

          Rules:
          - Only respond with ONE action line
          - Use exact pixel coordinates for clicks
          - If the task is complete, use ACTION: done
          - Be precise with coordinates

          What is your next action?"#,
        task
    );

    let text_part = Part {
        text: Some(prompt),
        inline_data: None,
    };

    let image_part = Part {
        text: None,
        inline_data: Some(InlineData {
            mime_type: "image/png".to_string(),
            data: based64_img,
        }),
    };

    let request = Request {
        contents: vec![Content {
            parts: vec![text_part, image_part],
        }],
    };

    let api_key = std::env::var("GEMINI_API_KEY").unwrap();

    let url = format!(
        "https://generativelanguage.googleapis.com/v1beta/models/gemini-2.0-flash:generateContent?key={}",
        api_key
    );

    // Send post request
    let client = reqwest::Client::new();
    let response = client.post(&url).json(&request).send().await.unwrap();

    let body: Response = response.json().await.unwrap();
    println!(
        "Response: {}",
        body.candidates[0].content.parts[0].text.clone()
    );

    body.candidates[0].content.parts[0].text.clone()
}
