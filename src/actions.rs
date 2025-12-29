#[derive(Debug)]
pub enum Action {
    Click { x: i32, y: i32 },
    Type { text: String },
    Scroll { direction: String, amount: i32 },
    Done { message: String },
}

pub fn parse_action(response: &str) -> Option<Action> {
    for line in response.lines() {
        let line = line.trim();
        if line.starts_with("ACTION:") {
            println!("Found Actions: {}", line);
            let parts: Vec<&str> = line.split_whitespace().collect();

            match parts[1] {
                "click" => {
                    let x: i32 = parts[2].parse().unwrap();
                    let y: i32 = parts[3].parse().unwrap();
                    return Some(Action::Click { x, y });
                }
                "type" => {
                    let text = parts[2..].join(" ");
                    return Some(Action::Type { text });
                }
                "scroll" => {
                    let direction = parts[2].to_string();
                    let amount: i32 = parts[3].parse().unwrap();
                    return Some(Action::Scroll { direction, amount });
                }
                "done" => {
                    let text = parts[2..].join(" ");
                    return Some(Action::Done { message: text });
                }
                _ => return None,
            }
        }
    }
    None
}
