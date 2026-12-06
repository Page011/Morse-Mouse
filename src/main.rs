use inputkit::{mouse, MouseButton};

fn main() {
    
    loop {
        if mouse::pressed(MouseButton::Left) {
            println!("Left Click");
        }
        if mouse::pressed(MouseButton::Right) {
            println!("Right Click");
        }
    }
}
