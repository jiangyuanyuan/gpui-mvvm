use gpui_kit::component::{
    ActiveTheme,
    button::Button,
    h_flex,
    input::{Input, InputEvent, InputState},
    label::Label,
    v_flex,
};
use gpui_kit::{
    AppContext, Context, Entity, FontWeight, IntoElement, ParentElement, Render, Styled,
    Subscription, Window,
};

use super::{UserViewModel, profile_view_model::ProfileViewModel};

pub(super) struct ProfileView {
    view_model: Entity<ProfileViewModel>,
    user: Entity<UserViewModel>,
    nickname: Entity<InputState>,
    signature: Entity<InputState>,
    _subscriptions: [Subscription; 4],
}

impl ProfileView {
    pub(super) fn new(
        user: Entity<UserViewModel>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let view_model = cx.new(|_| ProfileViewModel::default());
        let nickname = cx.new(|cx| {
            InputState::new(window, cx)
                .default_value(user.read(cx).nickname().clone())
                .placeholder("输入昵称，留空时显示访客")
        });
        let signature =
            cx.new(|cx| InputState::new(window, cx).placeholder("写一句话，仅用于本页预览"));
        let subscriptions = [
            cx.observe(&view_model, |_, _, cx| cx.notify()),
            cx.observe(&user, |_, _, cx| cx.notify()),
            cx.subscribe(&nickname, |this, input, event: &InputEvent, cx| {
                if let InputEvent::Change = event {
                    let name = input.read(cx).value();
                    this.user.update(cx, |user, cx| user.rename(name, cx));
                }
            }),
            cx.subscribe(&signature, |this, input, event: &InputEvent, cx| {
                if let InputEvent::Change = event {
                    let signature = input.read(cx).value();
                    this.view_model
                        .update(cx, |vm, cx| vm.edit_signature(signature, cx));
                }
            }),
        ];
        Self {
            view_model,
            user,
            nickname,
            signature,
            _subscriptions: subscriptions,
        }
    }
}

impl Render for ProfileView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let user = self.user.read(cx);
        let vm = self.view_model.read(cx);
        v_flex()
            .gap_3()
            .child(Label::new("昵称"))
            .child(Input::new(&self.nickname).id("nickname").aria_label("昵称"))
            .child(Label::new("个性签名"))
            .child(
                Input::new(&self.signature)
                    .id("signature")
                    .aria_label("个性签名"),
            )
            .child(
                h_flex()
                    .gap_2()
                    .child(Label::new("当前状态").text_color(cx.theme().muted_foreground))
                    .child(Label::new(user.status()).id("profile-status").flex_1())
                    .child(
                        Button::new("toggle-preview")
                            .label(vm.preview_action())
                            .on_click(window.listener_for(&self.view_model, |vm, _, _, cx| {
                                vm.toggle_preview(cx)
                            })),
                    ),
            )
            .children(vm.preview_signature().map(|signature| {
                v_flex()
                    .gap_1()
                    .p_3()
                    .rounded_lg()
                    .bg(cx.theme().muted)
                    .child(
                        Label::new(user.display_name().to_owned())
                            .id("preview-name")
                            .font_weight(FontWeight::SEMIBOLD)
                            .truncate(),
                    )
                    .child(
                        Label::new(signature)
                            .id("preview-signature")
                            .text_sm()
                            .truncate(),
                    )
            }))
    }
}
