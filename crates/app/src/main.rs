//! Point d'entrée de Roselet.
//!
//! `ROSELET_HOSTS_FILE` (fichier d'hôtes) et `ROSELET_SSH_CONFIG` (fichier importé à la place
//! de `~/.ssh/config`) permettent de faire des essais sans toucher à la vraie configuration.

// Windows, version publiée : pas de fenêtre de console noire derrière l'application.
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

use roselet_app::app::{App, WINDOW};
use roselet_app::fonts;

fn main() -> iced::Result {
    fonts::all()
        .into_iter()
        .fold(
            iced::application(App::boot, App::update, App::view),
            |app, font| app.font(font),
        )
        .default_font(fonts::UI)
        .subscription(App::subscription)
        .title(App::title)
        .theme(App::iced_theme)
        .window(iced::window::Settings {
            size: WINDOW,
            icon: fonts::window_icon(),
            ..iced::window::Settings::default()
        })
        .run()
}
