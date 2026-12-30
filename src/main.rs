#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod ui;

use ui::HymnApp;

fn main() -> iced::Result {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("warn")),
        )
        .init();

    iced::daemon(HymnApp::boot, HymnApp::update, HymnApp::view)
        .title(HymnApp::title)
        .subscription(HymnApp::subscription)
        .theme(HymnApp::theme)
        .run()
}
