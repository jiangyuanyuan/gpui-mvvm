use gpui_kit::{App, Bounds, KeyBinding, TitlebarOptions, WindowBounds, WindowOptions, px, size};

gpui_kit::actions!(gpui_mvvm, [Quit]);

pub(super) fn configure(cx: &mut App) -> WindowOptions {
    cx.on_action(|_: &Quit, cx| cx.quit());
    cx.bind_keys([KeyBinding::new("cmd-q", Quit, None)]);
    cx.on_window_closed(|cx, _| {
        if cx.windows().is_empty() {
            cx.quit();
        }
    })
    .detach();

    let bounds = Bounds::centered(None, size(px(460.), px(416.)), cx);
    WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(bounds)),
        window_min_size: Some(size(px(400.), px(396.))),
        titlebar: Some(TitlebarOptions {
            title: Some("gpui-mvvm".into()),
            ..Default::default()
        }),
        ..Default::default()
    }
}
