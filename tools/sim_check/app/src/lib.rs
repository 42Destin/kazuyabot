#![allow(dead_code, non_snake_case)]
#[macro_use] extern crate skyline;
#[macro_use] #[path="../../../../src/log.rs"] mod log;
#[path="../../../../src/brain/mod.rs"] mod brain;
#[path="../../../../src/config.rs"] mod config;
#[path="../../../../src/game_state.rs"] mod game_state;
#[path="../../../../src/input.rs"] mod input;
mod sim_tests;
mod export_reseau;

mod rematch { pub fn flush_log() {} pub fn toggle() -> bool { false } pub fn note_results() {} pub fn note_live() {} }
