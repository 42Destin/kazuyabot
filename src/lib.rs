#![feature(proc_macro_hygiene)]

#[macro_use]
mod log;
mod brain;
mod config;
mod game_state;
mod input;
mod rematch;

const VERSION: &str = "v447";

#[skyline::main(name = "kazuyabot")]
pub fn main() {
    log::set_version(VERSION);
    log::init();
    crate::log!("[kazuyabot] chargement de la version {}...", VERSION);
    input::install();
    rematch::install();
    rematch::load();
    brain::install();
    crate::log!("[kazuyabot] prêt. Active le bot avec ZR + X tenus 0,5 s (port : {:?}, auto si None)", config::BOT_ENTRY_ID);

    std::thread::spawn(|| {
        std::thread::sleep(std::time::Duration::from_secs(12));
        let title = format!("KAZUYABOT {} chargé\n\0", VERSION);
        let details = format!("Version du bot : {}\n\nZR + X tenus 0,5 s : donner / reprendre la main au bot.\nZR (appui court, en entraînement) : labo NUIT.\0", VERSION);
        skyline::error::show_error(43, &title, &details);
    });
}
