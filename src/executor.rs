use crate::actions::Action;
use enigo::{Button, Coordinate, Direction, Enigo, Keyboard, Mouse, Settings};

pub fn execute(action: Action, orig_width: u32, orig_height: u32, new_width: u32, new_height: u32) {
    let mut enigo = Enigo::new(&Settings::default()).unwrap();

    match action {
        Action::Click { x, y } => {
            let real_x = (x as f64 * orig_width as f64 / new_width as f64) as i32;
            let real_y = (y as f64 * orig_height as f64 / new_height as f64) as i32;
            println!(
                "Clicking at {}, {}, resized pos at {}, {}",
                x, y, real_x, real_y
            );
            enigo.move_mouse(real_x, real_y, Coordinate::Abs).unwrap();
            enigo.button(Button::Left, Direction::Click).unwrap();
        }
        Action::Type { text } => {
            println!("Typing: {}", text);
            enigo.text(&text).unwrap();
        }
        Action::Scroll { direction, amount } => {
            // TODO set direction based on direction
            if direction == "up" {
                enigo.scroll(-1 * amount, enigo::Axis::Vertical).unwrap();
            } else {
                enigo.scroll(amount, enigo::Axis::Vertical).unwrap();
            }

            println!("Scrolling in {} for {}", direction, amount)
        }
        Action::Done { message } => {
            println!("Task Complete: {}", message);
        }
    }
}
