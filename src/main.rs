use std::io::{self, Write};
use std::{thread, time::Duration};
fn main() {
    let mut x = 0;
    let width = 40;

    loop {
        print!("\r");
        for _ in 0..x {
            print!(" ");
        }

        print!("*");

        for _ in 0..(width - x - 1) {
            print!(" ");
        }

        io::stdout().flush().unwrap();

        x = (x + 1) % width;

        thread::sleep(Duration::from_millis(100));
    }
}
