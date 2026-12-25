mod account;
mod github;
mod network;

use account::AccountPages;
use gpui_kit::{App, AppContext, Application, component::Theme};

#[cfg(not(any(target_os = "ios", target_os = "android")))]
mod desktop;

/// Start the shared UI with a platform supplied by the host.
///
/// ```no_run
/// gpui_mvvm::run(gpui_kit::application());
/// ```
pub fn run(application: Application) {
    application
        .with_assets(gpui_kit::assets::Assets)
        .run(open_app);
}

fn open_app(cx: &mut App) {
    // Kit resolves its theme fonts at startup, before iOS has provided a usable fallback.
    #[cfg(target_os = "ios")]
    cx.text_system()
        .add_fonts(vec![std::borrow::Cow::Borrowed(ttf_noto_sans::REGULAR)])
        .expect("bundled Noto Sans must load before GPUI Kit initialization");
    gpui_kit::init(cx);
    Theme::sync_system_appearance(None, cx);

    #[cfg(not(any(target_os = "ios", target_os = "android")))]
    let options = desktop::configure(cx);
    #[cfg(any(target_os = "ios", target_os = "android"))]
    let options = gpui_kit::WindowOptions::default();

    let opening = gpui_kit::open_window(options, cx, |window, cx| {
        cx.new(|cx| AccountPages::new(window, cx))
    });
    cx.spawn(async move |cx| match opening.await {
        Ok(_) => cx.update(|cx| cx.activate(true)),
        Err(error) => {
            eprintln!("无法打开计数器窗口：{error:#}");
            cx.update(|cx| cx.quit());
        }
    })
    .detach();
}
