use inputkit::{mouse, MouseButton};
use std::time::{Duration, Instant};
use morsify::{MorseCode, Options, MorseCharacterSet};
use std::process;

fn main() {
    let options = Options {
        dash: '-',
        dot: '.',
        space: '/',
        separator: ' ',
        character_set_order: vec![
            MorseCharacterSet::Latin,
            MorseCharacterSet::Numbers,
            MorseCharacterSet::Punctuation,
            MorseCharacterSet::Greek,
        ],
    };
    let morse_code = MorseCode::new(options);
    let mut morse = String::from("");

    loop{
        if mouse::down(MouseButton::Left) {
            let start_timer = Instant::now();
            while !mouse::released(MouseButton::Left) {

            }
            let elapsed_time = start_timer.elapsed();

            if elapsed_time > Duration::from_millis(300) {
                morse.push_str(" ");
                println!("{}", morse);

            } else {
                morse.push_str(".");
                println!("{}", morse);
            }
        }

        if mouse::down(MouseButton::Right) {
            let start_timer = Instant::now();
            while !mouse::released(MouseButton::Right) {

            }
            let elapsed_time = start_timer.elapsed();

            if elapsed_time > Duration::from_millis(300) {
                let decoded = morse_code.decode(&morse);
                println!("Decoded: {}", decoded);
                process::exit(1);

            } else {
                morse.push_str("-");
                println!("{}", morse);
            }
        }
    }
}
