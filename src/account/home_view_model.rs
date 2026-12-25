use gpui_kit::Context;
use reqwest_middleware::Error;

use crate::{
    github,
    network::{self, RequestState},
};

#[derive(Default)]
pub(super) struct HomeViewModel {
    count: u32,
    stars: RequestState<u64>,
}

pub(super) struct RepositoryState {
    pub name: &'static str,
    pub status: String,
    pub action: &'static str,
    pub loading: bool,
}

impl HomeViewModel {
    pub(super) fn count(&self) -> u32 {
        self.count
    }

    pub(super) fn is_zero(&self) -> bool {
        self.count == 0
    }

    pub(super) fn can_increment(&self) -> bool {
        self.count < u32::MAX
    }

    pub(super) fn increment(&mut self, cx: &mut Context<Self>) {
        self.set_count(self.count.saturating_add(1), cx);
    }

    pub(super) fn decrement(&mut self, cx: &mut Context<Self>) {
        self.set_count(self.count.saturating_sub(1), cx);
    }

    pub(super) fn reset(&mut self, cx: &mut Context<Self>) {
        self.set_count(0, cx);
    }

    fn set_count(&mut self, count: u32, cx: &mut Context<Self>) {
        if self.count != count {
            self.count = count;
            cx.notify();
        }
    }

    pub(super) fn load_stars(&mut self, cx: &mut Context<Self>) {
        network::load(self, cx, |vm| &mut vm.stars, github::fetch_stars());
    }

    pub(super) fn repository(&self) -> RepositoryState {
        let (status, action) = match &self.stars {
            RequestState::Idle => ("GitHub Star 数".into(), "获取"),
            RequestState::Loading { .. } => ("正在获取 Star 数…".into(), "加载中"),
            RequestState::Ready(count) => (format!("{count} Stars"), "刷新"),
            RequestState::Failed(error) => (error_message(error), "重试"),
        };
        RepositoryState {
            name: github::REPOSITORY,
            status,
            action,
            loading: self.stars.is_loading(),
        }
    }
}

fn error_message(error: &Error) -> String {
    if let Some(status) = error.status() {
        format!("GitHub 返回 HTTP {}", status.as_u16())
    } else if error.is_timeout() {
        "请求超时，请重试".into()
    } else if error.is_decode() {
        "无法解析仓库数据".into()
    } else {
        "请求失败，请检查网络".into()
    }
}

#[cfg(test)]
mod tests {
    use gpui_kit::{AppContext, TestAppContext};

    use super::*;

    #[gpui_kit::test]
    fn count_stays_in_range_even_when_called_without_buttons(cx: &mut TestAppContext) {
        let vm = cx.new(|_| HomeViewModel {
            count: u32::MAX - 1,
            ..Default::default()
        });
        vm.update(cx, HomeViewModel::increment);
        vm.update(cx, HomeViewModel::increment);
        vm.read_with(cx, |vm, _| {
            assert_eq!(vm.count(), u32::MAX);
            assert!(!vm.can_increment());
        });

        vm.update(cx, HomeViewModel::reset);
        vm.update(cx, HomeViewModel::decrement);
        vm.read_with(cx, |vm, _| {
            assert_eq!(vm.count(), 0);
            assert!(vm.can_increment());
        });
    }

    #[gpui_kit::test]
    fn repository_offers_retry_then_refresh_without_resetting_count(cx: &mut TestAppContext) {
        let vm = cx.new(|_| HomeViewModel::default());
        let response = http::Response::builder().status(503).body("").unwrap();
        let error = reqwest::Response::from(response)
            .error_for_status()
            .unwrap_err();

        vm.update(cx, |vm, cx| {
            assert_eq!(vm.repository().action, "获取");
            network::load(
                vm,
                cx,
                |vm| &mut vm.stars,
                std::future::ready(Err(error.into())),
            );
            assert!(vm.repository().loading);
            vm.increment(cx);
        });
        cx.run_until_parked();
        vm.update(cx, |vm, cx| {
            let failed = vm.repository();
            assert!(!failed.loading);
            assert_eq!(failed.status, "GitHub 返回 HTTP 503");
            assert_eq!(failed.action, "重试");
            network::load(vm, cx, |vm| &mut vm.stars, std::future::ready(Ok(42)));
        });
        cx.run_until_parked();
        vm.read_with(cx, |vm, _| {
            let ready = vm.repository();
            assert!(!ready.loading);
            assert_eq!(ready.status, "42 Stars");
            assert_eq!(ready.action, "刷新");
            assert_eq!(vm.count(), 1);
        });
    }
}
