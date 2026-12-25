use gpui_kit::component::{
    ActiveTheme, ColorName, Colorize, Theme, h_flex,
    label::Label,
    scroll::ScrollableElement,
    tab::{Tab, TabBar},
    v_flex,
};
use gpui_kit::{
    AppContext, Bounds, Context, FontWeight, IntoElement, ParentElement, Render, Styled,
    TitlebarOptions, Window, WindowBounds, WindowOptions, div, px, size,
};

const PALETTES: &[(ColorName, &str)] = &[
    (ColorName::Indigo, "靛蓝"),
    (ColorName::Violet, "紫罗兰"),
    (ColorName::Purple, "紫色"),
    (ColorName::Fuchsia, "品红"),
    (ColorName::Pink, "粉红"),
    (ColorName::Rose, "玫红"),
    (ColorName::Red, "红色"),
    (ColorName::Orange, "橙色"),
    (ColorName::Amber, "琥珀"),
    (ColorName::Yellow, "黄色"),
    (ColorName::Lime, "青柠"),
    (ColorName::Green, "绿色"),
    (ColorName::Emerald, "翡翠"),
    (ColorName::Teal, "青绿"),
    (ColorName::Cyan, "青色"),
    (ColorName::Sky, "天蓝"),
    (ColorName::Blue, "蓝色"),
    (ColorName::Gray, "灰色"),
    (ColorName::Neutral, "中性灰"),
];
const SHADES: [usize; 11] = [50, 100, 200, 300, 400, 500, 600, 700, 800, 900, 950];

#[derive(Default)]
struct PaletteBrowser {
    selected: usize,
}

impl PaletteBrowser {
    fn tabs(&self, cx: &mut Context<Self>) -> TabBar {
        TabBar::new("palettes")
            .underline()
            .menu(true)
            .selected_index(self.selected)
            .children(PALETTES.iter().map(|(color, name)| {
                Tab::new()
                    .prefix(div().size_2().rounded_full().bg(color.scale(500)))
                    .label(*name)
            }))
            .on_click(cx.listener(|this, index, _, cx| {
                this.selected = *index;
                cx.notify();
            }))
    }

    fn swatches(&self, color: ColorName, cx: &Context<Self>) -> impl IntoElement {
        let muted = cx.theme().muted_foreground;
        h_flex()
            .w_full()
            .gap_3()
            .pb_4()
            .overflow_x_scrollbar()
            .id("swatches")
            .children(SHADES.map(|shade| {
                let fill = color.scale(shade);
                v_flex()
                    .w(px(112.))
                    .flex_shrink_0()
                    .gap_1()
                    .child(div().h(px(112.)).w_full().rounded_lg().bg(fill).mb_1())
                    .child(
                        Label::new(shade.to_string())
                            .id(("shade", shade))
                            .font_weight(FontWeight::MEDIUM),
                    )
                    .child(
                        Label::new(fill.to_hex())
                            .id(("hex", shade))
                            .text_sm()
                            .text_color(muted),
                    )
            }))
    }
}

impl Render for PaletteBrowser {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (color, name) = PALETTES[self.selected];
        v_flex()
            .size_full()
            .p_6()
            .gap_5()
            .bg(cx.theme().background)
            .child(self.tabs(cx))
            .child(
                h_flex()
                    .gap_3()
                    .child(
                        Label::new(name)
                            .id("palette-name")
                            .text_xl()
                            .font_weight(FontWeight::SEMIBOLD),
                    )
                    .child(Label::new(color.to_string()).text_color(cx.theme().muted_foreground)),
            )
            .child(self.swatches(color, cx))
    }
}

fn main() {
    gpui_kit::application()
        .with_assets(gpui_kit::assets::Assets)
        .run(|cx| {
            gpui_kit::init(cx);
            Theme::sync_system_appearance(None, cx);
            cx.on_window_closed(|cx, _| cx.quit()).detach();

            let bounds = Bounds::centered(None, size(px(720.), px(344.)), cx);
            let options = WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                window_min_size: Some(size(px(360.), px(344.))),
                titlebar: Some(TitlebarOptions {
                    title: Some("GPUI Kit · 色板".into()),
                    ..Default::default()
                }),
                ..Default::default()
            };
            let opening =
                gpui_kit::open_window(options, cx, |_, cx| cx.new(|_| PaletteBrowser::default()));
            cx.spawn(async move |cx| match opening.await {
                Ok(_) => cx.update(|cx| cx.activate(true)),
                Err(error) => {
                    eprintln!("无法打开色板窗口：{error:#}");
                    cx.update(|cx| cx.quit());
                }
            })
            .detach();
        });
}

#[cfg(test)]
mod tests {
    use super::PaletteBrowser;
    use gpui_kit::{
        AppContext, ScrollDelta, TestAppContext, component::Root, point, px, size,
        test::TestWindowExt,
    };

    #[gpui_kit::test]
    fn tabs_and_swatches_scroll_independently(cx: &mut TestAppContext) {
        cx.update(gpui_kit::init);
        let handle = cx.open_window(size(px(360.), px(344.)), |window, cx| {
            let page = cx.new(|_| PaletteBrowser::default());
            Root::new(page, window, cx)
        });
        cx.update_window(handle.into(), |_, window, cx| {
            window.render_frame(cx);
            assert_eq!(window.find("palette-name").value(), Some("靛蓝"));
            let first_hex = window.find(("hex", 100usize));
            window.within("palettes").click(1usize, cx);
            assert_eq!(window.find("palette-name").value(), Some("紫罗兰"));
            assert_ne!(window.find(("hex", 100usize)).value(), first_hex.value());

            let tab_x = window.within("palettes").find(1usize).bounds().left();
            let shade = ("shade", 200usize);
            let initial_x = window.find(shade).bounds().left();
            window.scroll(shade, ScrollDelta::Pixels(point(px(-60.), px(0.))), cx);
            let scrolled_x = window.find(shade).bounds().left();
            assert!(scrolled_x < initial_x);
            assert_eq!(
                window.within("palettes").find(1usize).bounds().left(),
                tab_x
            );

            window.within("palettes").scroll(
                1usize,
                ScrollDelta::Pixels(point(px(-60.), px(0.))),
                cx,
            );
            assert!(window.within("palettes").find(1usize).bounds().left() < tab_x);
            assert_eq!(window.find(shade).bounds().left(), scrolled_x);

            window.scroll(shade, ScrollDelta::Lines(point(0., -1.)), cx);
            assert!(window.find(shade).bounds().left() < scrolled_x);
        })
        .unwrap();
    }
}
