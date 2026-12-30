mod app;
mod entities;
mod features;
mod pages;
mod shared;
mod ui;
mod widgets;

use app::ServolioShell;
use gpui::{
    AppContext, Bounds, KeyBinding, Menu, MenuItem, QuitMode, TaskExt, WindowBounds,
    WindowOptions, actions, px, size,
};
use gpui_kit::component::Root;
use shared::assets::{AppAssets, set_macos_dock_icon};

actions!(servolio, [Quit]);

fn main() {
    gpui_kit::application()
        .with_assets(AppAssets)
        .with_quit_mode(QuitMode::LastWindowClosed)
        .run(|cx| {
            set_macos_dock_icon();
            let _ = cx.text_system().add_fonts(vec![
                std::borrow::Cow::Borrowed(include_bytes!("assets/fonts/Roboto-Regular.ttf")),
                std::borrow::Cow::Borrowed(include_bytes!("assets/fonts/RobotoMono-Regular.ttf")),
            ]);
            gpui_kit::init(cx);

            cx.on_action(|_: &Quit, cx| cx.quit());
            cx.bind_keys([KeyBinding::new("cmd-q", Quit, None)]);
            cx.set_menus(vec![Menu {
                name: "ServolioRust".into(),
                items: vec![MenuItem::action("Quit ServolioRust", Quit)],
                disabled: false,
            }]);

            let bounds = Bounds::centered(None, size(px(1200.0), px(780.0)), cx);

            cx.open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(bounds)),
                    titlebar: Some(gpui::TitlebarOptions {
                        appears_transparent: true,
                        ..Default::default()
                    }),
                    ..Default::default()
                },
                |window, cx| {
                    let shell = cx.new(|cx| ServolioShell::new(window, cx));
                    cx.new(|cx| Root::new(shell, window, cx))
                },
            )
            .detach_and_log_err(cx);

            cx.activate(true);
        });
}
