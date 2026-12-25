use gpui_kit::{Context, SharedString};

#[derive(Default)]
pub(super) struct ProfileViewModel {
    signature: SharedString,
    preview_visible: bool,
}

impl ProfileViewModel {
    pub(super) fn edit_signature(&mut self, signature: SharedString, cx: &mut Context<Self>) {
        if self.signature != signature {
            self.signature = signature;
            if self.preview_visible {
                cx.notify();
            }
        }
    }

    pub(super) fn toggle_preview(&mut self, cx: &mut Context<Self>) {
        self.preview_visible = !self.preview_visible;
        cx.notify();
    }

    pub(super) fn preview_action(&self) -> &'static str {
        if self.preview_visible {
            "收起预览"
        } else {
            "预览名片"
        }
    }

    pub(super) fn preview_signature(&self) -> Option<SharedString> {
        self.preview_visible.then(|| {
            if self.signature.trim().is_empty() {
                "还没有填写签名".into()
            } else {
                self.signature.clone()
            }
        })
    }
}
