mod app;
mod fonts;
mod icons;
mod layout;
mod message;
mod theme;
mod widgets;

use app::CortexApp;
use iced::window;

fn main() -> iced::Result {
    iced::application("Cortex IDE", CortexApp::update, CortexApp::view)
        .window(window::Settings {
            size: iced::Size::new(1200.0, 800.0),
            ..Default::default()
        })
        .theme(CortexApp::theme)
        .run()
}
