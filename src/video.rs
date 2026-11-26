use std::{
    io::{self, Stdout, Write},
    time::{Duration, Instant},
};

use crossterm::{
    cursor::{Hide, MoveTo, Show},
    event::{self, Event as TerminalEvent, KeyCode, KeyEvent, KeyEventKind},
    execute, queue,
    style::{Color, Print, ResetColor, SetForegroundColor},
    terminal::{self, Clear, ClearType, EnterAlternateScreen, LeaveAlternateScreen},
};

use crate::{
    art,
    stage::{BOOK_TITLES, Event, Scene},
};

const TICK_RATE: Duration = Duration::from_millis(33);

pub fn play(scenes: &[Scene]) -> io::Result<()> {
    terminal::enable_raw_mode()?;
    let _guard = TerminalGuard;
    let mut out = io::stdout();
    execute!(out, EnterAlternateScreen, Hide)?;

    let mut player = Player::new();
    let mut last_tick = Instant::now();

    loop {
        let now = Instant::now();
        let delta = now.saturating_duration_since(last_tick);
        last_tick = now;

        if !player.paused && !player.finished {
            player.elapsed += delta.mul_f64(player.speed);
            player.clock += delta;

            let duration = frame_duration(&scenes[player.scene].events[player.event]);
            if player.elapsed >= duration {
                player.next(scenes);
            }
        }

        render(&mut out, scenes, &player)?;

        if event::poll(TICK_RATE)?
            && let TerminalEvent::Key(key) = event::read()?
            && key.kind == KeyEventKind::Press
            && player.handle_key(key, scenes)
        {
            break;
        }
    }

    Ok(())
}

struct Player {
    scene: usize,
    event: usize,
    elapsed: Duration,
    clock: Duration,
    speed: f64,
    paused: bool,
    finished: bool,
}

impl Player {
    fn new() -> Self {
        Self {
            scene: 0,
            event: 0,
            elapsed: Duration::ZERO,
            clock: Duration::ZERO,
            speed: 1.0,
            paused: false,
            finished: false,
        }
    }

    fn handle_key(&mut self, key: KeyEvent, scenes: &[Scene]) -> bool {
        match key.code {
            KeyCode::Char('q') | KeyCode::Esc => return true,
            KeyCode::Char(' ') if !self.finished => self.paused = !self.paused,
            KeyCode::Right | KeyCode::Char('n') if !self.finished => self.next(scenes),
            KeyCode::Left | KeyCode::Char('p') => self.previous(scenes),
            KeyCode::Char('+') | KeyCode::Char('=') => self.speed = (self.speed * 2.0).min(8.0),
            KeyCode::Char('-') => self.speed = (self.speed / 2.0).max(0.25),
            KeyCode::Char('r') => *self = Self::new(),
            _ => {}
        }
        false
    }

    fn next(&mut self, scenes: &[Scene]) {
        if self.event + 1 < scenes[self.scene].events.len() {
            self.event += 1;
        } else if self.scene + 1 < scenes.len() {
            self.scene += 1;
            self.event = 0;
        } else {
            self.finished = true;
        }
        self.elapsed = Duration::ZERO;
    }

    fn previous(&mut self, scenes: &[Scene]) {
        if self.finished {
            self.finished = false;
            self.elapsed = Duration::ZERO;
            return;
        }
        if self.event > 0 {
            self.event -= 1;
        } else if self.scene > 0 {
            self.scene -= 1;
            self.event = scenes[self.scene].events.len() - 1;
        }
        self.elapsed = Duration::ZERO;
    }

    fn position(&self, scenes: &[Scene]) -> usize {
        scenes[..self.scene]
            .iter()
            .map(|scene| scene.events.len())
            .sum::<usize>()
            + self.event
            + 1
    }
}

fn render(out: &mut Stdout, scenes: &[Scene], player: &Player) -> io::Result<()> {
    let (width, height) = terminal::size()?;
    queue!(out, Clear(ClearType::All), MoveTo(0, 0))?;

    if width < 50 || height < 18 {
        centered(out, 0, width, "THE LORD OF THE RUST", Color::Yellow)?;
        centered(
            out,
            2,
            width,
            "Use a terminal of at least 50 x 18.",
            Color::White,
        )?;
        centered(out, 4, width, "Press q to quit.", Color::DarkGrey)?;
        return out.flush();
    }

    if player.finished {
        render_curtain(out, width, height)?;
        return out.flush();
    }

    let scene = &scenes[player.scene];
    let chapter = scenes[..=player.scene]
        .iter()
        .filter(|candidate| candidate.book == scene.book)
        .count();
    let book_color = book_color(scene.book);

    centered(out, 0, width, "THE LORD OF THE RUST", Color::Yellow)?;
    centered(
        out,
        1,
        width,
        &format!(
            "BOOK {}: {}",
            scene.book,
            BOOK_TITLES[(scene.book - 1) as usize]
        ),
        book_color,
    )?;
    centered(
        out,
        2,
        width,
        &format!("CHAPTER {chapter}: {}", scene.title.to_uppercase()),
        Color::White,
    )?;

    let art_lines = art::frame(scene.book, chapter as u8, player.clock);
    let art_height = (height - 10) as usize;
    let top_padding = art_height.saturating_sub(art_lines.len()) / 2;

    for (index, line) in art_lines.iter().take(art_height).enumerate() {
        centered(
            out,
            4 + (top_padding + index) as u16,
            width,
            line,
            book_color,
        )?;
    }

    let divider = height - 6;
    text(
        out,
        divider,
        1,
        width,
        &"-".repeat((width - 2) as usize),
        Color::DarkGrey,
    )?;

    let full_text = event_text(&scene.events[player.event]);
    let visible = (player.elapsed.as_millis() / 12) as usize;
    let revealed: String = full_text.chars().take(visible).collect();
    let lines = wrap(&revealed, (width - 4) as usize);

    for (index, line) in lines.iter().take(3).enumerate() {
        text(
            out,
            divider + 1 + index as u16,
            2,
            width,
            line,
            event_color(&scene.events[player.event]),
        )?;
    }

    let total: usize = scenes.iter().map(|scene| scene.events.len()).sum();
    let position = player.position(scenes);
    let filled = position * 24 / total;
    let progress = format!("{}{}", "#".repeat(filled), "-".repeat(24 - filled));
    let state = if player.paused { "PAUSED" } else { "PLAYING" };
    let status = format!(
        "{state}  {:.2}x  FRAME {position}/{total}  [{progress}]",
        player.speed
    );
    centered(out, height - 2, width, &status, Color::DarkGrey)?;
    centered(
        out,
        height - 1,
        width,
        "SPACE pause  LEFT/P previous  RIGHT/N next  +/- speed  R restart  Q quit",
        Color::White,
    )?;

    out.flush()
}

fn render_curtain(out: &mut Stdout, width: u16, height: u16) -> io::Result<()> {
    let middle = height / 2;
    centered(out, middle - 3, width, "THE END", Color::Yellow)?;
    centered(
        out,
        middle - 1,
        width,
        "All 62 chapters have been performed.",
        Color::White,
    )?;
    centered(
        out,
        middle,
        width,
        "The Ring was dropped. The actors were not.",
        Color::Green,
    )?;
    centered(
        out,
        middle + 3,
        width,
        "R restart   Q quit",
        Color::DarkGrey,
    )?;
    Ok(())
}

fn event_text(event: &Event) -> String {
    match event {
        Event::Action(text) => (*text).to_owned(),
        Event::Dialogue { speaker, text } => format!("{}: {}", speaker.to_uppercase(), text),
        Event::Code(source) => format!("> {source}"),
    }
}

fn event_color(event: &Event) -> Color {
    match event {
        Event::Action(_) => Color::White,
        Event::Dialogue { .. } => Color::Yellow,
        Event::Code(_) => Color::Cyan,
    }
}

fn frame_duration(event: &Event) -> Duration {
    let length = event_text(event).chars().count() as u64;
    Duration::from_millis(1_800 + length * 30)
}

fn book_color(book: u8) -> Color {
    match book {
        1 => Color::Green,
        2 => Color::Cyan,
        3 => Color::Yellow,
        4 => Color::Magenta,
        5 => Color::Red,
        _ => Color::Blue,
    }
}

fn wrap(value: &str, width: usize) -> Vec<String> {
    let mut lines = vec![String::new()];

    for word in value.split_whitespace() {
        let line = lines.last_mut().expect("one line always exists");
        if !line.is_empty() && line.len() + word.len() + 1 > width {
            lines.push(word.to_owned());
        } else {
            if !line.is_empty() {
                line.push(' ');
            }
            line.push_str(word);
        }
    }

    lines
}

fn centered(out: &mut Stdout, row: u16, width: u16, value: &str, color: Color) -> io::Result<()> {
    let length = value.chars().count() as u16;
    let column = width.saturating_sub(length) / 2;
    text(out, row, column, width, value, color)
}

fn text(
    out: &mut Stdout,
    row: u16,
    column: u16,
    terminal_width: u16,
    value: &str,
    color: Color,
) -> io::Result<()> {
    let available = terminal_width.saturating_sub(column) as usize;
    let clipped: String = value.chars().take(available).collect();
    queue!(
        out,
        MoveTo(column, row),
        SetForegroundColor(color),
        Print(clipped),
        ResetColor
    )
}

struct TerminalGuard;

impl Drop for TerminalGuard {
    fn drop(&mut self) {
        let _ = terminal::disable_raw_mode();
        let _ = execute!(io::stdout(), ResetColor, Show, LeaveAlternateScreen);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::stage::{act, say};

    #[test]
    fn navigation_crosses_chapter_boundaries() {
        let scenes = vec![
            Scene {
                book: 1,
                title: "One",
                events: vec![act("First"), say("Sam", "Second")],
            },
            Scene {
                book: 1,
                title: "Two",
                events: vec![act("Third")],
            },
        ];
        let mut player = Player::new();

        assert_eq!(player.position(&scenes), 1);
        player.next(&scenes);
        assert_eq!((player.scene, player.event), (0, 1));
        player.next(&scenes);
        assert_eq!((player.scene, player.event), (1, 0));
        assert_eq!(player.position(&scenes), 3);

        player.next(&scenes);
        assert!(player.finished);
        player.previous(&scenes);
        assert!(!player.finished);
        assert_eq!((player.scene, player.event), (1, 0));

        player.previous(&scenes);
        assert_eq!((player.scene, player.event), (0, 1));
    }
}
