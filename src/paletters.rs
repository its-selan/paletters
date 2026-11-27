use std::io::{self, Write};
use std::panic;

use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyModifiers};
use crossterm::terminal::{self, disable_raw_mode, enable_raw_mode};

const HIDE_CURSOR: &str = "\x1b[?25l";
const SHOW_CURSOR: &str = "\x1b[?25h";
const CLEAR_SCREEN: &str = "\x1b[2J\x1b[H";
const CLEAR_TO_EOL: &str = "\x1b[K";
const RESET: &str = "\x1b[0m";
const BG_TERMINAL_DEFAULT: &str = "\x1b[49m";

const COLORS: [&str; 7] = [
    "\x1b[41m",
    "\x1b[42m",
    "\x1b[43m",
    "\x1b[44m",
    "\x1b[45m",
    "\x1b[46m",
    "\x1b[47m",
];

fn restore_terminal() {
    let _ = disable_raw_mode();
    let mut stdout = io::stdout().lock();
    let _ = write!(stdout, "{}{}{}", RESET, SHOW_CURSOR, CLEAR_SCREEN);
    let _ = stdout.flush();
}

struct TerminalGuard;

impl TerminalGuard {
    fn init() -> io::Result<Self> {
        enable_raw_mode()?;
        let guard = Self;
        let mut stdout = io::stdout().lock();
        write!(stdout, "{}{}", CLEAR_SCREEN, HIDE_CURSOR)?;
        stdout.flush()?;
        Ok(guard)
    }
}

impl Drop for TerminalGuard {
    fn drop(&mut self) {
        restore_terminal();
    }
}

fn push_spaces(buf: &mut String, count: usize) {
    buf.extend(std::iter::repeat(' ').take(count));
}

fn draw_paletters(buf: &mut String) -> io::Result<()> {
    let (cols, rows) = terminal::size()?;
    let cols = cols as usize;
    let rows = rows as usize;

    let patch_w = 6;
    let patch_h = 7;
    let gap = 2;
    let step_size = 2;
    let num_patches = COLORS.len();

    let total_w = (num_patches * patch_w) + ((num_patches - 1) * gap);
    let start_x = cols.saturating_sub(total_w) / 2;
    let start_y = rows.saturating_sub(patch_h) / 2;

    buf.clear();
    buf.push_str("\x1b[H");
    buf.push_str(HIDE_CURSOR);

    for y in 0..rows.saturating_sub(1) {
        if y >= start_y && y < start_y + patch_h {
            let curr_row_in_patch = y - start_y;
            buf.push_str(BG_TERMINAL_DEFAULT);
            push_spaces(buf, start_x);

            for (i, &color_code) in COLORS.iter().enumerate() {
                if curr_row_in_patch == 0 {
                    buf.push_str(color_code);
                    push_spaces(buf, patch_w - step_size);
                    buf.push_str(BG_TERMINAL_DEFAULT);
                    push_spaces(buf, step_size);
                } else if curr_row_in_patch == patch_h - 1 {
                    buf.push_str(BG_TERMINAL_DEFAULT);
                    push_spaces(buf, step_size);
                    buf.push_str(color_code);
                    push_spaces(buf, patch_w - step_size);
                } else {
                    buf.push_str(color_code);
                    push_spaces(buf, patch_w);
                }

                if i < num_patches - 1 {
                    buf.push_str(BG_TERMINAL_DEFAULT);
                    push_spaces(buf, gap);
                }
            }

            buf.push_str(RESET);
            buf.push_str(CLEAR_TO_EOL);
        } else {
            buf.push_str(RESET);
            buf.push_str(CLEAR_TO_EOL);
        }
        buf.push_str("\r\n");
    }

    buf.push_str(RESET);
    buf.push_str(CLEAR_TO_EOL);

    let mut stdout = io::stdout().lock();
    stdout.write_all(buf.as_bytes())?;
    stdout.flush()
}

fn main() -> io::Result<()> {
    let default_hook = panic::take_hook();
    panic::set_hook(Box::new(move |info| {
        restore_terminal();
        default_hook(info);
    }));

    let _guard = TerminalGuard::init()?;
    let mut frame_buf = String::with_capacity(8192);

    draw_paletters(&mut frame_buf)?;

    loop {
        match event::read()? {
            Event::Key(KeyEvent {
                code: KeyCode::Char('c'),
                modifiers,
                ..
            }) if modifiers.contains(KeyModifiers::CONTROL) => break,
            Event::Resize(_, _) => draw_paletters(&mut frame_buf)?,
            _ => {}
        }
    }

    Ok(())
}
