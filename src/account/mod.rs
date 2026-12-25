mod home;
mod home_view_model;
mod profile;
mod profile_view_model;
mod user_view_model;

#[cfg(test)]
mod tests;

use gpui_kit::component::{
    ActiveTheme,
    tab::{Tab, TabBar},
    v_flex,
};
use gpui_kit::{
    AppContext, Context, Entity, InteractiveElement, IntoElement, ParentElement, Render,
    StatefulInteractiveElement, Styled, Window, px,
};

use home::HomeView;
use profile::ProfileView;
use user_view_model::UserViewModel;

pub(crate) struct AccountPages {
    home: Entity<HomeView>,
    profile: Entity<ProfileView>,
    selected: usize,
}

impl AccountPages {
    pub(crate) fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        // 两个页面各持有一个强引用，切换 Tab 时只改变当前展示的页面。
        let user = cx.new(|_| UserViewModel::default());
        let home = cx.new(|cx| HomeView::new(user.clone(), cx));
        let profile = cx.new(|cx| ProfileView::new(user, window, cx));
        Self {
            home,
            profile,
            selected: 0,
        }
    }
}

impl Render for AccountPages {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let page = match self.selected {
            0 => self.home.clone().into_any_element(),
            _ => self.profile.clone().into_any_element(),
        };

        let visible = window.fully_visible_bounds();
        let viewport = window.viewport_size();
        let padding = if gpui_kit::is_mobile() || visible.size.width < px(400.) {
            px(12.)
        } else {
            px(24.)
        };
        v_flex()
            .size_full()
            .pt(visible.top() + padding)
            .pb(viewport.height - visible.bottom() + padding)
            .pl(visible.left() + padding)
            .pr(viewport.width - visible.right() + padding)
            .gap_4()
            .bg(cx.theme().background)
            .child(
                TabBar::new("pages")
                    .underline()
                    .selected_index(self.selected)
                    .child(Tab::new().label("首页"))
                    .child(Tab::new().label("个人资料"))
                    .on_click(cx.listener(|this, index, _, cx| {
                        this.selected = *index;
                        cx.notify();
                    })),
            )
            .child(
                v_flex()
                    .id("page-scroll")
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .child(
                        v_flex()
                            .size_full()
                            .min_h(px(300.))
                            .flex_shrink_0()
                            .child(page),
                    ),
            )
    }
}
