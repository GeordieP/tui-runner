pub mod app;
pub mod config;
pub mod models;
pub mod tui;
pub mod ui;

use std::os::unix::process::CommandExt;

fn main() {
    match config::load_config("tui-nav.toml") {
        Ok(tree) => {
            tui::setup_panic_hook();
            let mut terminal = tui::init_terminal().expect("Failed to initialize terminal");

            let mut app_state = app::AppState::new(tree);
            let res = app_state.run(&mut terminal);

            drop(terminal);
            tui::restore_terminal().expect("Failed to restore terminal");

            if let Err(err) = res {
                eprintln!("Application error: {:?}", err);
                std::process::exit(1);
            }

            if let Some(cmd_node) = app_state.command_to_run {
                if let models::Node::Command { executable, args, .. } = cmd_node {
                    let mut cmd = std::process::Command::new(&executable);
                    cmd.args(&args);
                    
                    // exec replaces the current process. It only returns if it fails.
                    let err = cmd.exec();
                    
                    // If we get here, exec failed (e.g. binary not found)
                    let error_msg = format!("Failed to execute '{}': {}", executable, err);
                    
                    // Re-initialize terminal to show the error screen
                    if let Ok(mut terminal) = tui::init_terminal() {
                        let _ = app::run_error_screen(&mut terminal, &error_msg);
                        let _ = tui::restore_terminal();
                    } else {
                        eprintln!("{}", error_msg);
                    }
                    std::process::exit(1);
                }
            }
        }
        Err(e) => {
            let error_msg = format!("Configuration Error:\n{}", e);
            if let Ok(mut terminal) = tui::init_terminal() {
                let _ = app::run_error_screen(&mut terminal, &error_msg);
                let _ = tui::restore_terminal();
            } else {
                eprintln!("{}", error_msg);
            }
            std::process::exit(1);
        }
    }
}
