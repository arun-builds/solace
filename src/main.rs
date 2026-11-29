use std::io::{self, Write};
use std::{thread, time::Duration};

fn draw(x: u16, y: u16, symbol: char) {
    print!("\x1b[{};{}H{}", y + 1, x + 1, symbol);
}

fn main() {
    let width = 40;
    let height = 20;

    let mut x = 0;
    let mut y = 0;

    print!("\x1b[2J"); // clear termnial

    loop {
        draw(x, y, '*');

        io::stdout().flush().unwrap();

        thread::sleep(Duration::from_millis(100));

        draw(x, y, ' ');

        x += 1;
        y += 1;

        if x >= width || y >= height {
            x = 0;
            y = 0;
        }
    }
}
