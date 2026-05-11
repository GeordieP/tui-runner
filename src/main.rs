pub mod config;
pub mod models;

fn main() {
    match config::load_config("tui-nav.toml") {
        Ok(tree) => {
            println!("Successfully loaded config:");
            println!("{:#?}", tree);
        }
        Err(e) => {
            eprintln!("Error loading config: {}", e);
            std::process::exit(1);
        }
    }
}
