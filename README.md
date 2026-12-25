# gpui-mvvm

用 Rust 和 [GPUI Kit](https://gpui-kit.com/) 编写的应用。桌面、iOS 和 Android 共用页面、ViewModel 和网络层。首页和个人资料共享昵称和勿扰状态。点击首页的加号或减号可调整计数，点击「重置」归零。计数保存在内存中，重新打开应用时从 0 开始。

窗口下方的「获取」会向 [GitHub 仓库接口](https://api.github.com/repos/longbridge/gpui-kit) 发起 HTTPS GET 请求，显示 `longbridge/gpui-kit` 的 Star 数。启动时不会自动请求，也不会上传本地计数。请求期间可继续操作计数器。请求超时为 10 秒，成功后可刷新，失败后可重试。

## 在 macOS 上运行

准备好 rustup 和 Xcode 命令行工具后，在仓库根目录运行以下命令。项目通过 `rust-toolchain.toml` 选用 Rust 1.100.1。

```sh
cargo run --locked
```

首次构建会下载并编译依赖。关闭窗口或按 ⌘Q 退出。其他平台的环境准备见 [GPUI Kit 安装说明](https://gpui-kit.com/docs/installation/)。

## 在 iOS 上运行

在 Apple Silicon Mac 上安装完整的 Xcode 和 iOS 模拟器运行时，启动一台 iPhone 模拟器。在仓库根目录执行以下命令。

```sh
rustup target add aarch64-apple-ios-sim
./ios/build.sh run
```

有多台模拟器运行时，用 `SIMULATOR_UDID=<设备 UDID> ./ios/build.sh run` 指定目标。省略 `run` 只构建模拟器包，产物为 `target/aarch64-apple-ios-sim/debug/gpui-mvvm.app`。

构建 ARM64 真机调试包时使用以下命令。

```sh
rustup target add aarch64-apple-ios
./ios/build.sh device
```

产物为 `target/aarch64-apple-ios/debug/gpui-mvvm.app`。最低系统版本为 iOS 16。安装到真机前还需为 [Info.plist](ios/Info.plist) 的 Bundle ID 配置匹配的描述文件，并用 Apple 开发证书签名。

## 在 Android 上运行

在 macOS 或 Linux 上准备 JDK 17、Bash、Python 3、Android SDK Platform 36、Platform Tools 和 NDK `28.2.13676358`。将 `ANDROID_HOME` 指向 SDK 目录。当前构建包含 `arm64-v8a`，最低 API 26，模拟器也需选择 ARM64 镜像。

```sh
rustup target add aarch64-linux-android
cd android
./gradlew assembleDebug
```

产物为 `android/build/outputs/apk/debug/gpui-mvvm-debug.apk`。仅连接一台模拟器时，在 `android/` 目录运行以下命令即可安装并启动。

```sh
adb -e install -r build/outputs/apk/debug/gpui-mvvm-debug.apk
adb -e shell am start -n dev.gpui.starter/dev.gpui.mobile.GpuiInputActivity
```

## 平台入口与限制

[共享入口](src/lib.rs) 初始化 GPUI Kit、主题和页面。[桌面配置](src/desktop.rs) 管理窗口和退出快捷键。[iOS 入口](src/main.rs) 使用 `gpui_platform` 并随包加载 Noto Sans。[Android 入口](android/src/lib.rs) 使用独立的 Cargo 工程，Gradle 会从同一版 [gpui-mobile](https://github.com/itsbalamurali/gpui-mobile/tree/a6d4262a4d2b5cb75faf609b9e325e4df08f78c4) 构建 Rust 动态库并复制 Java 输入法桥接代码。桌面和 iOS 构建无需下载 Android 后端。

[GPUI Kit 移动端](https://gpui-kit.com/docs/mobile/) 仍处于实验阶段。Android 和 iOS 的 HTTPS 使用 WebPKI 根证书，不会自动信任手机上另行安装的私有 CA。桌面使用系统根证书。为避开模拟器 Vulkan 驱动在设置调试名称时的崩溃，Android 调试构建只对 `wgpu-types` 关闭调试断言，业务代码仍保留调试断言。

## 页面独享和跨页面共享的 ViewModel

[AccountPages](src/account/mod.rs) 管理两个 Tab，每个页面创建自己的 ViewModel，同时持有同一个用户实体。

| ViewModel | 持有者 | 状态 |
| --- | --- | --- |
| [HomeViewModel](src/account/home_view_model.rs) | [首页](src/account/home.rs) | 计数、GitHub 请求和错误提示 |
| [ProfileViewModel](src/account/profile_view_model.rs) | [个人资料](src/account/profile.rs) | 个性签名草稿、名片预览的展开状态 |
| [UserViewModel](src/account/user_view_model.rs) | 两个页面共享 | 昵称、勿扰状态 |

### 运行后试一试

1. 在「首页」加一次计数，点击「开启勿扰」。
2. 切到「个人资料」，确认状态为「勿扰中」。输入昵称和个性签名，点击「预览名片」。预览中的昵称来自共享数据，签名来自个人资料页。
3. 切回「首页」，问候语会显示新昵称，计数仍为 1。点击「重置」再返回个人资料，签名和预览状态仍然保留。

### 页面如何共享数据

`AccountPages::new` 只创建一次用户实体。`clone()` 复制实体句柄，两个页面读写同一份用户数据。

```rust
let user = cx.new(|_| UserViewModel::default());
let home = cx.new(|cx| HomeView::new(user.clone(), cx));
let profile = cx.new(|cx| ProfileView::new(user, window, cx));
```

每个页面在创建时用 `cx.observe` 分别订阅自己的 ViewModel 和共享的用户实体。修改昵称或切换勿扰会通知两个页面。编辑签名和切换预览只更新个人资料页，调整计数只更新首页的 ViewModel。输入框和光标由 View 管理。

切换 Tab 会保留两个页面及其请求。释放其中一个页面后，另一个仍可使用共享数据。最后一个强引用释放时，对应的 ViewModel 随之销毁。所有状态只保存在内存中，勿扰状态仅在应用内展示，不改变系统设置。

## 在 ViewModel 中发起请求

[HomeViewModel](src/account/home_view_model.rs) 用 `stars: RequestState<u64>` 保存请求状态，由按钮事件调用以下方法。[github.rs](src/github.rs) 复用 HTTP 客户端并读取仓库的 `stargazers_count`，更换仓库只需修改 `REPOSITORY`。避免在 `render()` 中发起请求。

```rust
fn load_stars(&mut self, cx: &mut Context<Self>) {
    network::load(self, cx, |vm| &mut vm.stars, github::fetch_stars());
}
```

[network::load](src/network/request.rs) 在 GPUI 后台执行器上运行请求，提供 Tokio 上下文，并在前台更新 ViewModel 字段和发送变更通知。ViewModel 将 `Idle`、`Loading`、`Ready(value)`、`Failed(error)` 转成 View 可直接显示的 `RepositoryState`。异步请求需要返回 `reqwest_middleware::Result<T>`，请求和结果都要满足 `Send + 'static`。

每个接口使用独立的状态字段。加载期间对同一字段的重复请求会被忽略，其他字段可以并行加载。最后一个 ViewModel 强引用释放时，未完成的请求随之取消。切换标签时如果保留了 ViewModel，请求会继续执行。要主动取消，可在 ViewModel 中写入 `self.stars = RequestState::Idle` 并调用 `cx.notify()`。

## 网络拦截器

[src/network/mod.rs](src/network/mod.rs) 的 `with_interceptors` 按顺序注册 [拦截器](src/network/interceptors.rs)。请求按注册顺序执行，响应按相反顺序返回。

1. `CommonHeaders` 补齐 `User-Agent` 和 `Accept: application/json`，保留调用方显式设置的值。
2. `RequestLog` 只在 Debug 下启用，记录方法、最终状态和收到响应头前的总耗时。日志不包含 URL、请求头或正文。
3. `CheckStatus` 用 `error_for_status()` 将 HTTP 4xx、5xx 转为错误，业务层只解析成功响应。

连接池、超时和重试由 `reqwest` 负责。单次请求可用 `.timeout(...)` 覆盖默认的 10 秒。只有目标主机的 GET 遇到 502 或 504 才允许自动重试一次，仍受客户端重试预算约束。界面的「重试」是用户主动发起的新请求。

新增拦截器时，实现 `reqwest_middleware::Middleware`，在 `next.run(request, extensions).await` 前后处理请求和响应，再在 `with_interceptors` 中用 `.with(...)` 注册。

## 验证

```sh
cargo fmt --all --check
cargo check --workspace --all-targets --locked
cargo clippy --workspace --all-targets --all-features --locked -- -D warnings
cargo test --workspace --all-features --all-targets --locked
cargo test --doc --locked
cargo fmt --manifest-path android/Cargo.toml --check
```

测试通过 GPUI Kit 的 `test-support` 在无界面窗口中检查跨页面状态同步、ViewModel 释放、计数器交互和 320 × 568 窗口中的按钮位置，并用本地回环 HTTP 服务验证请求头、重试次数、HTTP 错误和 JSON 解析。运行测试无需访问 GitHub。移动端的打包和启动需按上文分别验证。
