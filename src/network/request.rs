use async_compat::CompatExt;
use gpui_kit::{AppContext, Context, Task};
use reqwest_middleware::{Error, Result};

#[derive(Default)]
pub(crate) enum RequestState<T> {
    #[default]
    Idle,
    Loading {
        _task: Task<()>,
    },
    Ready(T),
    Failed(Error),
}

impl<T> RequestState<T> {
    pub(crate) fn is_loading(&self) -> bool {
        matches!(self, Self::Loading { .. })
    }
}

/// 同一字段只运行一个请求。字段必须始终指向同一处状态，替换它或释放持有它的实体会取消任务。
pub(crate) fn load<V: 'static, T: Send + 'static>(
    owner: &mut V,
    cx: &mut Context<V>,
    field: fn(&mut V) -> &mut RequestState<T>,
    request: impl Future<Output = Result<T>> + Send + 'static,
) {
    let state = field(owner);
    if state.is_loading() {
        return;
    }

    let pending = cx.background_spawn(request.compat());
    let task = cx.spawn(async move |owner, cx| {
        let result = pending.await;
        if let Some(owner) = owner.upgrade() {
            owner.update(cx, |owner, cx| {
                *field(owner) = match result {
                    Ok(value) => RequestState::Ready(value),
                    Err(error) => RequestState::Failed(error),
                };
                cx.notify();
            });
        }
    });
    *state = RequestState::Loading { _task: task };
    cx.notify();
}

#[cfg(test)]
mod tests {
    use std::{cell::RefCell, future, rc::Rc, sync::Arc};

    use gpui_kit::{AppContext, TestAppContext};

    use super::{RequestState, load};

    #[derive(Default)]
    struct Page {
        stars: RequestState<u64>,
    }

    #[gpui_kit::test]
    fn notifies_on_failure_and_successful_retry(cx: &mut TestAppContext) {
        let page = cx.new(|_| Page::default());
        let events = Rc::new(RefCell::new(Vec::new()));
        let recorded = events.clone();
        let _subscription = cx.update(|cx| {
            cx.observe(&page, move |page, cx| {
                let event = match &page.read(cx).stars {
                    RequestState::Idle => "idle",
                    RequestState::Loading { .. } => "loading",
                    RequestState::Ready(42) => "ready",
                    RequestState::Failed(error) if error.is_status() => "failed",
                    _ => panic!("unexpected request result"),
                };
                recorded.borrow_mut().push(event);
            })
        });

        let response = http::Response::builder().status(503).body("").unwrap();
        let error = reqwest::Response::from(response)
            .error_for_status()
            .unwrap_err();
        page.update(cx, |page, cx| {
            load(
                page,
                cx,
                |page| &mut page.stars,
                future::ready(Err(error.into())),
            );
        });
        cx.run_until_parked();
        page.update(cx, |page, cx| {
            load(page, cx, |page| &mut page.stars, future::ready(Ok(42)));
        });
        cx.run_until_parked();

        assert_eq!(*events.borrow(), ["loading", "failed", "loading", "ready"]);
    }

    #[gpui_kit::test]
    fn ignores_duplicates_and_cancels_when_page_is_released(cx: &mut TestAppContext) {
        let page = cx.new(|_| Page::default());
        let resource = Arc::new(());
        let weak = Arc::downgrade(&resource);
        page.update(cx, |page, cx| {
            load(page, cx, |page| &mut page.stars, async move {
                let _resource = resource;
                future::pending().await
            });
            load(page, cx, |page| &mut page.stars, async {
                panic!("duplicate request was polled");
            });
        });
        cx.run_until_parked();
        assert!(weak.upgrade().is_some());

        drop(page);
        cx.update(|_| {});
        cx.run_until_parked();
        assert!(weak.upgrade().is_none());
    }
}
