use gpui_kit::*;
use gpui_kit::component::v_flex;

struct Hello;

impl Render for Hello {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        v_flex()
            .size_full()
            .items_center()
            .justify_center()
            .child(div().child("Hello, GPUI Kit").text_2xl())
            .child(div().child("第一章：窗口与环境").text_sm().text_color(rgba(0x00000060)))
    }
}

fn main() {
    application().with_assets(assets::Assets).run(|cx| {
        init(cx);
        open_window(
            WindowOptions {
                titlebar: Some(TitlebarOptions {
                    title: Some(SharedString::new("GPUI Kit 学习")),
                    appears_transparent: false,
                    traffic_light_position: None,
                }),
                window_bounds: Some(WindowBounds::Windowed(Bounds::centered(
                    None,
                    size(px(600.), px(400.)),
                    cx,
                ))),
                ..Default::default()
            },
            cx,
            |_, c| c.new(|_| Hello),
        )
        .detach_and_log_err(cx);
    });
}
