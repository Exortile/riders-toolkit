//! This crate provides a Rust implementation along with a graphical user interface to interact
//! with the many files of Sonic Riders for the GameCube. Previously, a lot of these tools were
//! behind multiple other tools, along with most of them being command-line tools. This crate aims
//! to alleviate some of that, by unifying a lot of the tools into a singular, centralized
//! application.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")] // hide console window on Windows in release
#![warn(missing_docs)]

mod app;
mod dioxus_app;
pub mod riders;
pub mod util;
mod views;

use dioxus::prelude::*;

fn main() {
    env_logger::init();

    dioxus::launch(dioxus_app::App);
}
