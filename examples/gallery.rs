use gpui_kit_assets::Assets;
use gpui_linux_look_and_feel::gpui_component::Root;
use gpui_linux_look_and_feel::{
    ActionRow, AppWindow, EmptyState, HeaderBar, Layout, SelectionMode, SidebarList, Toast,
    ToggleChip, app_icon,
    gpui::{
        AnyView, App, AppContext as _, Context, IntoElement, ParentElement as _, Render,
        Styled as _, Window,
    },
    gpui_component::{
        button::{Button, ButtonVariants as _},
        h_flex,
        input::InputState,
        v_flex,
    },
    init, layout, set_layout, toast, window_options,
};

const CHIPS: [&str; 3] = ["Music", "Video", "Images"];

struct Gallery {
    chips: [bool; 3],
}

impl Render for Gallery {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let this = cx.entity();
        let chips = CHIPS.iter().enumerate().map(|(i, label)| {
            let this = this.clone();
            ToggleChip::new(("chip", i), *label)
                .selected(self.chips[i])
                .on_toggle(move |on, _, cx| {
                    this.update(cx, |g, cx| {
                        g.chips[i] = on;
                        cx.notify();
                    })
                })
        });
        let mut empty =
            EmptyState::new("Nothing selected").description("Pick a row in the sidebar.");
        if let Some(icon) = app_icon("folder", 64) {
            empty = empty.icon(icon);
        }
        v_flex()
            .size_full()
            .p_4()
            .gap_4()
            .child(h_flex().gap_2().children(chips))
            .child(empty)
            .child(
                ActionRow::new(Button::new("save").primary().label("Save"))
                    .secondary(Button::new("cancel").label("Cancel")),
            )
            .child(
                h_flex()
                    .gap_2()
                    .child(
                        Button::new("toast")
                            .label("Show toast")
                            .on_click(|_, window, cx| toast(window, cx, Toast::new("Saved"))),
                    )
                    .child(
                        Button::new("layout")
                            .label("Toggle layout")
                            .on_click(|_, _, cx| {
                                let next = match layout(cx) {
                                    Layout::Gnome => Layout::Kde,
                                    Layout::Kde => Layout::Gnome,
                                };
                                set_layout(next, cx);
                            }),
                    ),
            )
    }
}

fn main() {
    gpui_platform::application()
        .with_assets(Assets)
        .run(|cx: &mut App| {
            if let Err(e) = init(cx) {
                eprintln!("the OS theme was not installed: {e}");
            }
            let options = window_options(cx);
            let opened = cx.open_window(options, |window, cx| {
                let search = cx.new(|cx| InputState::new(window, cx).placeholder("Search"));
                let rows = ["Inbox", "Starred", "Archive"]
                    .map(|name| (app_icon("folder", 16), name.into()))
                    .to_vec();
                let sidebar = cx.new(|_| SidebarList::new(rows, SelectionMode::Multi));
                let content = cx.new(|_| Gallery { chips: [false; 3] });
                let app = cx.new(|cx| {
                    AppWindow::new(window, cx)
                        .header(move |_, _| {
                            HeaderBar::new().title("Gallery").search(search.clone())
                        })
                        .sidebar(AnyView::from(sidebar))
                        .content(AnyView::from(content))
                });
                cx.new(|cx| Root::new(app, window, cx))
            });
            if let Err(e) = opened {
                eprintln!("could not open the window: {e}");
                cx.quit();
            }
        });
}
