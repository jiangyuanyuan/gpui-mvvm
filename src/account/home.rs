use gpui_kit::component::{
    ActiveTheme, Disableable, IconName, Sizable,
    button::{Button, ButtonVariants},
    h_flex,
    label::Label,
    v_flex,
};
use gpui_kit::{
    AppContext, Context, Entity, FontWeight, IntoElement, ParentElement, Render, Styled,
    Subscription, Window, px,
};

use super::{UserViewModel, home_view_model::HomeViewModel};

pub(super) struct HomeView {
    view_model: Entity<HomeViewModel>,
    user: Entity<UserViewModel>,
    _subscriptions: [Subscription; 2],
}

impl HomeView {
    pub(super) fn new(user: Entity<UserViewModel>, cx: &mut Context<Self>) -> Self {
        let view_model = cx.new(|_| HomeViewModel::default());
        let subscriptions = [
            cx.observe(&view_model, |_, _, cx| cx.notify()),
            cx.observe(&user, |_, _, cx| cx.notify()),
        ];
        Self {
            view_model,
            user,
            _subscriptions: subscriptions,
        }
    }

    fn user_header(&self, window: &Window, cx: &Context<Self>) -> impl IntoElement {
        let user = self.user.read(cx);
        h_flex()
            .gap_3()
            .child(
                Label::new(user.greeting())
                    .id("greeting")
                    .flex_1()
                    .min_w_0()
                    .text_lg()
                    .font_weight(FontWeight::SEMIBOLD)
                    .truncate(),
            )
            .child(
                Label::new(user.status())
                    .id("home-status")
                    .text_sm()
                    .text_color(cx.theme().muted_foreground),
            )
            .child(
                Button::new("toggle-status")
                    .label(user.status_action())
                    .on_click(
                        window.listener_for(&self.user, |user, _, _, cx| {
                            user.toggle_do_not_disturb(cx)
                        }),
                    ),
            )
    }

    fn repository_row(&self, window: &Window, cx: &Context<Self>) -> impl IntoElement {
        let repository = self.view_model.read(cx).repository();

        h_flex()
            .w_full()
            .max_w(px(336.))
            .border_t_1()
            .border_color(cx.theme().border)
            .pt_4()
            .gap_3()
            .child(IconName::Github)
            .child(
                v_flex()
                    .flex_1()
                    .child(Label::new(repository.name).font_weight(FontWeight::MEDIUM))
                    .child(
                        Label::new(repository.status)
                            .id("star-status")
                            .text_sm()
                            .text_color(cx.theme().muted_foreground),
                    ),
            )
            .child(
                Button::new("fetch-stars")
                    .label(repository.action)
                    .loading(repository.loading)
                    .disabled(repository.loading)
                    .on_click(
                        window.listener_for(&self.view_model, |vm, _, _, cx| vm.load_stars(cx)),
                    ),
            )
    }

    fn counter(&self, window: &Window, cx: &Context<Self>) -> impl IntoElement {
        let vm = self.view_model.read(cx);
        v_flex()
            .flex_1()
            .items_center()
            .justify_center()
            .gap_6()
            .child(
                Label::new(vm.count().to_string())
                    .id("count")
                    .text_size(px(60.))
                    .line_height(px(76.))
                    .font_weight(FontWeight::SEMIBOLD),
            )
            .child(
                h_flex()
                    .gap_3()
                    .child(
                        Button::new("decrement")
                            .large()
                            .w(px(80.))
                            .icon(IconName::Minus)
                            .accessibility_label("减一")
                            .disabled(vm.is_zero())
                            .on_click(
                                window.listener_for(&self.view_model, |vm, _, _, cx| {
                                    vm.decrement(cx)
                                }),
                            ),
                    )
                    .child(
                        Button::new("reset")
                            .large()
                            .ghost()
                            .label("重置")
                            .disabled(vm.is_zero())
                            .on_click(
                                window.listener_for(&self.view_model, |vm, _, _, cx| vm.reset(cx)),
                            ),
                    )
                    .child(
                        Button::new("increment")
                            .primary()
                            .large()
                            .w(px(80.))
                            .icon(IconName::Plus)
                            .accessibility_label("加一")
                            .disabled(!vm.can_increment())
                            .on_click(
                                window.listener_for(&self.view_model, |vm, _, _, cx| {
                                    vm.increment(cx)
                                }),
                            ),
                    ),
            )
            .child(self.repository_row(window, cx))
    }
}

impl Render for HomeView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        v_flex()
            .flex_1()
            .gap_3()
            .child(self.user_header(window, cx))
            .child(self.counter(window, cx))
    }
}

#[cfg(test)]
mod tests {
    use std::{cell::Cell, rc::Rc};

    use super::{HomeView, HomeViewModel, UserViewModel};
    use gpui_kit::{AppContext, TestAppContext, component::Root, test::TestWindowExt};

    #[gpui_kit::test]
    fn view_observes_changes_and_releases_its_view_model(cx: &mut TestAppContext) {
        let view = cx.new(|cx| {
            let user = cx.new(|_| UserViewModel::default());
            HomeView::new(user, cx)
        });
        let vm = view.read_with(cx, |view, _| view.view_model.downgrade());
        let notified = Rc::new(Cell::new(false));
        let flag = notified.clone();
        let _subscription = cx.update(|cx| cx.observe(&view, move |_, _| flag.set(true)));

        vm.update(cx, HomeViewModel::increment).unwrap();
        assert!(notified.get());

        drop(view);
        cx.update(|_| {});
        assert!(vm.upgrade().is_none());
    }

    #[gpui_kit::test]
    fn counter_buttons_update_the_display_and_stop_at_zero(cx: &mut TestAppContext) {
        cx.update(gpui_kit::init);
        let (_, cx) = cx.add_window_view(|window, cx| {
            let home = cx.new(|cx| {
                let user = cx.new(|_| UserViewModel::default());
                HomeView::new(user, cx)
            });
            Root::new(home, window, cx)
        });

        cx.update(|window, cx| {
            window.render_frame(cx);
            assert_eq!(window.find("count").value(), Some("0"));
            assert_eq!(window.find("star-status").value(), Some("GitHub Star 数"));
            let fetch = window.find("fetch-stars");
            assert_eq!(fetch.label(), Some("获取"));
            assert_eq!(fetch.disabled(), None);
            assert_eq!(window.find("decrement").disabled(), Some(true));
            assert_eq!(window.find("reset").disabled(), Some(true));

            window.click("increment", cx);
            window.click("increment", cx);
            assert_eq!(window.find("count").value(), Some("2"));
            window.click("decrement", cx);
            assert_eq!(window.find("count").value(), Some("1"));
            window.click("reset", cx);
            assert_eq!(window.find("count").value(), Some("0"));
            window.click("decrement", cx);
            assert_eq!(window.find("count").value(), Some("0"));
        });
    }
}
