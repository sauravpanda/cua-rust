use crate::actions::Action;
use enigo::{Button, Coordinate, Direction, Enigo, Keyboard, Mouse, Settings};

pub fn execute(action: Action) {
    let mut enigo = Enigo::new(&Settings::default()).unwrap();

    match action {
        Action::Click { x, y } => {
            println!("Clicking at {}, {}", x, y);
            enigo.move_mouse(x, y, Coordinate::Abs).unwrap();
            enigo.click(Button::Left, Direction::Click).unwrap();
        }
        Action::Type { text } => {
            println!("Typing: {}", text);
            enigo.text(&text);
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
