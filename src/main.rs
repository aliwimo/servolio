
use gpui::{
    App, AppContext, Bounds, Context, IntoElement, ParentElement,
    QuitMode, Render, SharedString, Styled, TaskExt, Window,
    WindowBounds, WindowOptions, div, px, rgb, size,
};
use gpui_platform::application;

struct Servolio {
    title: SharedString,
}

impl Render for Servolio {
    fn render(
        &mut self,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> impl IntoElement {
        div()
            .size_full()
            .flex()
            .flex_col()
            .justify_center()
            .items_center()
            .gap_3()
            .bg(rgb(0x18181b))
            .text_color(rgb(0xffffff))
            .child(
                div()
                    .text_3xl()
                    .child(self.title.clone()),
            )
            .child(
                div()
                    .text_sm()
                    .text_color(rgb(0xa1a1aa))
                    .child("Local and remote server management"),
            )
    }
}

fn main() {
    application()
        .with_quit_mode(QuitMode::LastWindowClosed)
        .run(|cx: &mut App| {
            let bounds = Bounds::centered(
                None,
                size(px(1100.0), px(720.0)),
                cx,
            );

            cx.open_window(
                WindowOptions {
                    window_bounds: Some(
                        WindowBounds::Windowed(bounds)
                    ),
                    ..Default::default()
                },
                |_, cx| {
                    cx.new(|_| Servolio {
                        title: "Servolio".into(),
                    })
                },
            )
            .detach_and_log_err(cx);

            cx.activate(true);
        });
}
