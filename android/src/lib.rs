use android_activity::AndroidApp;
use gpui_mobile::{android::jni, gpui::Application};

// SAFETY: android-activity expects one unmangled Rust entry point with this exact signature.
#[unsafe(no_mangle)]
fn android_main(app: AndroidApp) {
    android_logger::init_once(
        android_logger::Config::default()
            .with_max_level(log::LevelFilter::Info)
            .with_tag("gpui-mvvm"),
    );
    jni::install_panic_hook();
    let _platform = jni::init_platform(&app);
    let Some(platform) = jni::shared_platform() else {
        log::error!("GPUI Android platform failed to initialize");
        return;
    };
    gpui_mvvm::run(Application::with_platform(platform.into_rc()));
}
