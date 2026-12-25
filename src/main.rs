#[cfg(target_os = "ios")]
fn main() {
    gpui_mvvm::run(gpui_platform::application());
}

#[cfg(not(any(target_os = "ios", target_os = "android")))]
fn main() {
    gpui_mvvm::run(gpui_kit::application());
}

#[cfg(target_os = "android")]
compile_error!("Android uses android/Cargo.toml to build a NativeActivity library.");
