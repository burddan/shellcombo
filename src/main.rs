mod app;
mod bigtext;
mod editor;
mod game;
mod juice;
mod levels;
mod nvim;
mod record;
mod ui;
mod vim;
mod vimlevels;
mod vimui;

use std::{
    io,
    time::{Duration, Instant},
};

use ratatui::{
    DefaultTerminal,
    crossterm::event::{self, Event, KeyEventKind},
};

/// 60 quadros por segundo.
const FRAME: Duration = Duration::from_micros(16_667);

fn main() -> io::Result<()> {
    let mut terminal = ratatui::init();
    let result = run(&mut terminal);
    ratatui::restore();
    result
}

fn run(terminal: &mut DefaultTerminal) -> io::Result<()> {
    let mut app = app::App::new();
    let mut last = Instant::now();
    while !app.quit {
        let frame_start = Instant::now();
        let dt = app.update(frame_start - last);
        last = frame_start;
        terminal.draw(|frame| app.draw(frame, dt))?;

        // lê todas as teclas que chegarem até a hora do próximo quadro
        let deadline = frame_start + FRAME;
        loop {
            let timeout = deadline.saturating_duration_since(Instant::now());
            if !event::poll(timeout)? {
                break;
            }
            if let Event::Key(key) = event::read()?
                && key.kind == KeyEventKind::Press
            {
                app.key(key);
            }
            if app.quit {
                break;
            }
        }
    }
    Ok(())
}
