pub mod app;
pub mod config;
pub mod models;
pub mod tui;
pub mod ui;

fn main() {
    match config::load_config("tui-nav.toml") {
        Ok(tree) => {
            tui::setup_panic_hook();
            let mut terminal = tui::init_terminal().expect("Failed to initialize terminal");

            let mut app = app::AppState::new(tree);
            let res = app.run(&mut terminal);

            tui::restore_terminal().expect("Failed to restore terminal");

            if let Err(err) = res {
                eprintln!("Application error: {:?}", err);
                std::process::exit(1);
            }

            if let Some(cmd) = app.command_to_run {
                println!("Command to run: {:?}", cmd);
                // The actual exec logic will be added in a later task
            }
        }
        Err(e) => {
            eprintln!("Error loading config: {}", e);
            std::process::exit(1);
        }
    }
}
