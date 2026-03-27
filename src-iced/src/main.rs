mod api;
mod app;
mod fonts;
mod icons;
mod layout;
mod message;
mod screenshot;
mod theme;
mod widgets;

use app::CortexApp;
use iced::window;

fn main() -> iced::Result {
    iced::application("Cortex IDE", CortexApp::update, CortexApp::view)
        .window(window::Settings {
            size: iced::Size::new(1920.0, 1080.0),
            position: window::Position::default(),
            resizable: true,
            decorations: false, // Custom titlebar with Iced controls
            ..Default::default()
        })
        .theme(CortexApp::theme)
        .subscription(CortexApp::subscription)
        .run()
}
