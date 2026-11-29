use crossterm::{
    cursor::{Hide, MoveTo, Show},
    event::{self, Event, KeyCode, KeyModifiers},
    execute, queue,
    style::Print,
    terminal::{
        self, Clear, ClearType, EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode,
        enable_raw_mode,
    },
};

use rand::RngExt;
use std::io::{self, Stdout, Write};
use std::thread;
use std::time::{Duration, Instant};

struct Star {
    x: f32,
    y: u16,
    speed: f32,
    symbol: char,
}

impl Star {
    fn random(width: u16, height: u16) -> Self {
        let mut rng = rand::rng();

        let depth = rng.random_range(1..=3);

        let (symbol, speed) = match depth {
            1 => ('.', 2.0),
            2 => ('+', 5.0),
            3 => ('*', 10.0),
            _ => unreachable!(),
        };

        Self {
            x: rng.random_range(0.0..width as f32),
            y: rng.random_range(0..height),
            speed,
            symbol,
        }
    }

    fn update(&mut self, width: u16, dt: f32) {
        self.x = (self.x + self.speed * dt) % width as f32;
    }

    fn render(&self, buffer: &mut Buffer) {
        buffer.set(self.x as u16, self.y, self.symbol);
    }
}

// Buffer

struct Buffer {
    width: u16,
    height: u16,
    cells: Vec<char>, //flattened 1d array
}

impl Buffer {
    fn new(width: u16, height: u16) -> Self {
        Self {
            width,
            height,
            cells: vec![' '; width as usize * height as usize],
        }
    }

    fn set(&mut self, x: u16, y: u16, symbol: char) {
        if x >= self.width || y >= self.height {
            return;
        }

        let index = y as usize * self.width as usize + x as usize;

        self.cells[index] = symbol;
    }

    fn clear(&mut self) {
        self.cells.fill(' ');
    }
}

// Renderer

fn render_diff(stdout: &mut Stdout, previous: &Buffer, current: &Buffer) -> io::Result<()> {
    let width = current.width as usize;

    for i in 0..current.cells.len() {
        if previous.cells[i] != current.cells[i] {
            let x = (i % width) as u16;
            let y = (i / width) as u16;

            queue!(stdout, MoveTo(x, y), Print(current.cells[i]))?;
        }
    }

    stdout.flush()?;

    Ok(())
}

// world generation

fn generate_stars(width: u16, height: u16, count: usize) -> Vec<Star> {
    let mut stars = Vec::with_capacity(count);

    for _ in 0..count {
        stars.push(Star::random(width, height));
    }

    stars
}

fn run(stdout: &mut Stdout) -> io::Result<()> {
    let (width, height) = terminal::size()?;

    let mut width = width.max(1);
    let mut height = height.max(1);

    let star_count = 100;

    let mut stars = generate_stars(width, height, star_count);

    let mut previous = Buffer::new(width, height);
    let mut current = Buffer::new(width, height);

    let mut last_frame = Instant::now();

    loop {
        while event::poll(Duration::ZERO)? {
            match event::read()? {
                Event::Key(key) => {
                    if key.code == KeyCode::Char('q')
                        || (key.code == KeyCode::Char('c')
                            && key.modifiers.contains(KeyModifiers::CONTROL))
                    {
                        return Ok(());
                    }
                }

                Event::Resize(new_width, new_height) => {
                    width = new_width.max(1);
                    height = new_height.max(1);

                    stars = generate_stars(width, height, star_count);

                    previous = Buffer::new(width, height);
                    current = Buffer::new(width, height);

                    queue!(stdout, Clear(ClearType::All))?;
                }

                _ => {}
            }
        }

        // Calculate delta time
        let now = Instant::now();

        let dt = now.duration_since(last_frame).as_secs_f32();

        last_frame = now;

        // Update the simulation
        for star in &mut stars {
            star.update(width, dt);
        }

        // Prepare an empty frame
        current.clear();

        // Render stars into the frame buffer
        for star in &stars {
            star.render(&mut current);
        }

        // Send only changed cells to the terminal
        render_diff(stdout, &previous, &current)?;

        // Swap the buffers
        std::mem::swap(&mut previous, &mut current);

        // Frame pacing
        thread::sleep(Duration::from_millis(33));
    }
}

fn main() -> io::Result<()> {
    let mut stdout = io::stdout();

    enable_raw_mode()?;

    let result = execute!(stdout, EnterAlternateScreen, Hide, Clear(ClearType::All))
        .and_then(|_| run(&mut stdout));

    let screen_result = execute!(stdout, Show, LeaveAlternateScreen);

    let raw_result = disable_raw_mode();

    result?;
    screen_result?;
    raw_result?;

    Ok(())
}
