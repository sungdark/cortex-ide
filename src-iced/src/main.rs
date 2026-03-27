mod api;
mod app;
mod dialog;
mod fonts;
mod icons;
mod layout;
mod message;
mod screenshot;
mod settings;
mod theme;
mod widgets;

use app::CortexApp;
use iced::window;

fn main() -> iced::Result {
    iced::application(|| CortexApp::default(), CortexApp::update, CortexApp::view)
        .window(window::Settings {
            size: iced::Size::new(1920.0, 1080.0),
            position: window::Position::default(),
            resizable: true,
            decorations: false,
            ..Default::default()
        })
        .theme(CortexApp::theme)
        .subscription(CortexApp::subscription)
        .run()
}
