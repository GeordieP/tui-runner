use std::io::{self, stdout, Stdout};

use crossterm::{
    cursor::Show,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
    ExecutableCommand,
};
use ratatui::{backend::CrosstermBackend, Terminal};

/// Initialize the terminal into raw mode with an alternate screen.
pub fn init_terminal() -> io::Result<Terminal<CrosstermBackend<Stdout>>> {
    enable_raw_mode()?;
    stdout().execute(EnterAlternateScreen)?;
    Terminal::new(CrosstermBackend::new(stdout()))
}

/// Restore the terminal to its original state.
pub fn restore_terminal() -> io::Result<()> {
    stdout().execute(LeaveAlternateScreen)?;
    stdout().execute(Show)?;
    disable_raw_mode()?;
    Ok(())
}

/// Setup a panic hook to ensure the terminal is restored even if the application panics.
pub fn setup_panic_hook() {
    let original_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |panic_info| {
        // We intentionally ignore the Result here since we're already panicking
        let _ = restore_terminal();
        original_hook(panic_info);
    }));
}
