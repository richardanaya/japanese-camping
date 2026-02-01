use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyModifiers};
use std::time::Duration;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum InputCommand {
    MoveUp,
    MoveDown,
    MoveLeft,
    MoveRight,
    Rest,
    Quit,
    None,
}

pub fn poll_input(timeout_ms: u64) -> std::io::Result<InputCommand> {
    if event::poll(Duration::from_millis(timeout_ms))? {
        if let Event::Key(key_event) = event::read()? {
            return Ok(handle_key_event(key_event));
        }
    }
    Ok(InputCommand::None)
}

fn handle_key_event(key: KeyEvent) -> InputCommand {
    match key.code {
        // WASD movement
        KeyCode::Char('a') | KeyCode::Left => InputCommand::MoveLeft,
        KeyCode::Char('s') | KeyCode::Down => InputCommand::MoveDown,
        KeyCode::Char('w') | KeyCode::Up => InputCommand::MoveUp,
        KeyCode::Char('d') | KeyCode::Right => InputCommand::MoveRight,

        // Other commands
        KeyCode::Char('r') => InputCommand::Rest,
        KeyCode::Char('q') => InputCommand::Quit,

        // Ctrl+C to quit
        KeyCode::Char('c') if key.modifiers.contains(KeyModifiers::CONTROL) => InputCommand::Quit,

        _ => InputCommand::None,
    }
}
