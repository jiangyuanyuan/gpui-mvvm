use gpui_kit::{Context, SharedString};

#[derive(Default)]
pub(super) struct UserViewModel {
    nickname: SharedString,
    do_not_disturb: bool,
}

impl UserViewModel {
    pub(super) fn nickname(&self) -> &SharedString {
        &self.nickname
    }

    pub(super) fn display_name(&self) -> &str {
        match self.nickname.trim() {
            "" => "访客",
            name => name,
        }
    }

    pub(super) fn greeting(&self) -> String {
        format!("你好，{}", self.display_name())
    }

    pub(super) fn rename(&mut self, nickname: SharedString, cx: &mut Context<Self>) {
        if self.nickname != nickname {
            self.nickname = nickname;
            cx.notify();
        }
    }

    pub(super) fn status(&self) -> &'static str {
        if self.do_not_disturb {
            "勿扰中"
        } else {
            "在线"
        }
    }

    pub(super) fn status_action(&self) -> &'static str {
        if self.do_not_disturb {
            "关闭勿扰"
        } else {
            "开启勿扰"
        }
    }

    pub(super) fn toggle_do_not_disturb(&mut self, cx: &mut Context<Self>) {
        self.do_not_disturb = !self.do_not_disturb;
        cx.notify();
    }
}
