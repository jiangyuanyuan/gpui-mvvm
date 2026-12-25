use gpui_kit::{AppContext, TestAppContext, component::Root, px, size, test::TestWindowExt};

use super::{AccountPages, HomeView, ProfileView, UserViewModel};

#[gpui_kit::test]
fn profile_and_home_share_changes_across_tab_switches(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    let (_, cx) = cx.add_window_view(|window, cx| {
        let pages = cx.new(|cx| AccountPages::new(window, cx));
        Root::new(pages, window, cx)
    });
    cx.update(|window, cx| {
        window.render_frame(cx);
        assert_eq!(window.find("greeting").value(), Some("你好，访客"));
        window.click("increment", cx);
        window.within("pages").click(1usize, cx);
        assert_eq!(window.find("profile-status").value(), Some("在线"));
        window.click("nickname", cx);
        window.input("小满", cx);
    });
    cx.update(|window, cx| {
        window.within("pages").click(0usize, cx);
        assert_eq!(window.find("greeting").value(), Some("你好，小满"));
        assert_eq!(window.find("count").value(), Some("1"));
        assert_eq!(window.find("star-status").value(), Some("GitHub Star 数"));
        window.click("toggle-status", cx);
        assert_eq!(window.find("home-status").value(), Some("勿扰中"));
        window.within("pages").click(1usize, cx);
        assert_eq!(window.find("profile-status").value(), Some("勿扰中"));
        assert_eq!(window.find("nickname").value(), Some("小满"));
    });
}

#[gpui_kit::test]
fn only_the_last_page_releases_the_shared_user(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    let cx = cx.add_empty_window();
    let (home, profile, weak) = cx.update(|window, cx| {
        let user = cx.new(|_| UserViewModel::default());
        let weak = user.downgrade();
        let home = cx.new(|cx| HomeView::new(user.clone(), cx));
        let profile = cx.new(|cx| ProfileView::new(user, window, cx));
        (home, profile, weak)
    });

    drop(profile);
    cx.update(|_, cx| {
        weak.update(cx, UserViewModel::toggle_do_not_disturb)
            .unwrap();
        assert_eq!(
            weak.read_with(cx, |user, _| user.status()).unwrap(),
            "勿扰中"
        );
    });
    drop(home);
    cx.update(|_, _| {});
    assert!(weak.upgrade().is_none());
}

#[gpui_kit::test]
fn profile_preview_and_home_count_are_independent(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    let handle = cx.open_window(size(px(400.), px(396.)), |window, cx| {
        let pages = cx.new(|cx| AccountPages::new(window, cx));
        Root::new(pages, window, cx)
    });
    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);
        assert!(window.find("fetch-stars").bounds().bottom() <= window.viewport_size().height);
        window.click("increment", cx);
        window.within("pages").click(1usize, cx);
        window.click("nickname", cx);
        window.input("小满", cx);
        window.click("signature", cx);
        window.input("在路上", cx);
    })
    .unwrap();
    cx.update_window(handle.into(), |_, window, cx| {
        window.click("toggle-preview", cx);
        assert!(
            window.find("preview-signature").bounds().bottom() <= window.viewport_size().height
        );
        assert_eq!(window.find("preview-name").value(), Some("小满"));
        assert_eq!(window.find("preview-signature").value(), Some("在路上"));
        window.within("pages").click(0usize, cx);
        assert_eq!(window.find("count").value(), Some("1"));
        assert_eq!(window.find("greeting").value(), Some("你好，小满"));
        window.click("reset", cx);
        window.click("toggle-status", cx);
        window.within("pages").click(1usize, cx);
        assert_eq!(window.find("profile-status").value(), Some("勿扰中"));
        assert_eq!(window.find("preview-signature").value(), Some("在路上"));
        window.click("toggle-preview", cx);
        assert_eq!(window.find("toggle-preview").label(), Some("预览名片"));
    })
    .unwrap();
}

#[gpui_kit::test]
fn editing_the_preview_does_not_notify_shared_user_observers(cx: &mut TestAppContext) {
    use std::{cell::Cell, rc::Rc};

    cx.update(gpui_kit::init);
    let user = cx.new(|_| UserViewModel::default());
    let notified = Rc::new(Cell::new(false));
    let flag = notified.clone();
    let _subscription = cx.update(|cx| cx.observe(&user, move |_, _| flag.set(true)));
    let window = cx.open_window(size(px(400.), px(396.)), |window, cx| {
        let profile = cx.new(|cx| ProfileView::new(user, window, cx));
        Root::new(profile, window, cx)
    });

    cx.update_window(window.into(), |_, window, cx| {
        window.render_frame(cx);
        window.click("toggle-preview", cx);
        assert_eq!(window.find("preview-name").value(), Some("访客"));
        window.click("signature", cx);
        window.input("晴天", cx);
    })
    .unwrap();
    cx.run_until_parked();
    assert!(!notified.get());

    cx.update_window(window.into(), |_, window, cx| {
        window.render_frame(cx);
        assert_eq!(window.find("preview-signature").value(), Some("晴天"));
        window.click("nickname", cx);
        window.input("小满", cx);
    })
    .unwrap();
    cx.run_until_parked();
    assert!(notified.get());
}

#[gpui_kit::test]
fn a_phone_width_keeps_the_counter_and_repository_actions_visible(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    let phone = size(px(320.), px(568.));
    let handle = cx.open_window(phone, |window, cx| {
        let pages = cx.new(|cx| AccountPages::new(window, cx));
        Root::new(pages, window, cx)
    });
    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);
        for id in ["toggle-status", "increment", "decrement", "fetch-stars"] {
            let bounds = window.find(id).bounds();
            assert!(
                bounds.left() >= px(0.) && bounds.right() <= phone.width,
                "{id}"
            );
            assert!(
                bounds.top() >= px(0.) && bounds.bottom() <= phone.height,
                "{id}"
            );
        }
        window.click("increment", cx);
        assert_eq!(window.find("count").value(), Some("1"));
        window.within("pages").click(1usize, cx);
        window.click("toggle-preview", cx);
        assert_eq!(window.find("preview-name").value(), Some("访客"));
    })
    .unwrap();
}
