use crate::error::CuaError;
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

pub async fn send_screenshot(
    based64_img: String,
    task: String,
    history: &[String],
    width: u32,
    height: u32,
) -> Result<String, CuaError> {
    let history_text = if history.is_empty() {
        "This is the first step".to_string()
    } else {
        history.join("\n")
    };

    let prompt = format!(
        r#"You are a computer control agent. You look at screenshots and decide what action to take. Once the task is done, return the done output.

          TASK: {}

          IMAGE SIZE: {}x{} pixels. Coordinates start at (0,0) in the TOP-LEFT corner.

          Previous ACTIONS:
          {}

          First, think through these steps:
           1. EVALUATION: Did the previous action succeed? What changed on screen?
           2. MEMORY: What have I learned? What state is the application in?
           3. NEXT_GOAL: What should I do next to complete the task?
           4. ACTION: What specific action should I take?

           Then respond in this EXACT format:
           EVALUATION: <your assessment of previous action, or "First step" if no previous action>
           MEMORY: <key observations about current screen state>
           NEXT_GOAL: <what you're trying to achieve next>
           ACTION: <one of: click X Y | type TEXT | scroll up/down PIXELS | done MESSAGE>

          Look at the screen and respond with exactly ONE action in this format:
          ACTION: click <x> <y>
          ACTION: type <text>
          ACTION: scroll <up|down> <pixels>
          ACTION: done <message>

          Rules:
          - If the task is complete, use ACTION: done <success message>
          - If you see the result of your previous action worked, move to the next step or finish
          - Do NOT repeat the same click if the menu is already open
          - Be precise with coordinates

          Respond now:"#,
        task, width, height, history_text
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

    let api_key = std::env::var("GEMINI_API_KEY").map_err(|_| CuaError::MissingApiKey)?;

    let url = format!(
        "https://generativelanguage.googleapis.com/v1beta/models/gemini-2.0-flash:generateContent?key={}",
        api_key
    );

    // Send post request
    let client = reqwest::Client::new();
    let response = client
        .post(&url)
        .json(&request)
        .send()
        .await
        .map_err(|e| CuaError::ApiError(e.to_string()))?;

    let body: Response = response
        .json()
        .await
        .map_err(|e| CuaError::ParseError(e.to_string()))?;
    println!(
        "Response: {}",
        body.candidates[0].content.parts[0].text.clone()
    );

    Ok(body.candidates[0].content.parts[0].text.clone())
}
