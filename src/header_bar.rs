use gpui::{
    AnyElement, App, Entity, InteractiveElement as _, IntoElement, ParentElement as _, RenderOnce,
    SharedString, Styled as _, Window, div, px,
};
use gpui_component::{
    TitleBar,
    input::{Input, InputState},
    toolbar::Toolbar,
};

use crate::layout::{client_chrome, layout};

#[derive(IntoElement, Default)]
pub struct HeaderBar {
    title: Option<SharedString>,
    start: Option<AnyElement>,
    end: Option<AnyElement>,
    search: Option<Entity<InputState>>,
}

impl HeaderBar {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = Some(title.into());
        self
    }

    pub fn start(mut self, start: impl IntoElement) -> Self {
        self.start = Some(start.into_any_element());
        self
    }

    pub fn end(mut self, end: impl IntoElement) -> Self {
        self.end = Some(end.into_any_element());
        self
    }

    pub fn search(mut self, search: Entity<InputState>) -> Self {
        self.search = Some(search);
        self
    }
}

fn search_field(state: &Entity<InputState>) -> impl IntoElement {
    // Keeps the press from reaching TitleBar's drag and window-menu handlers.
    div()
        .w(px(280.))
        .on_any_mouse_down(|_, _, cx| cx.stop_propagation())
        .child(Input::new(state))
}

impl RenderOnce for HeaderBar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        match client_chrome(layout(cx), window.window_decorations()) {
            true => {
                let center = match &self.search {
                    Some(search) => search_field(search).into_any_element(),
                    None => div().children(self.title).into_any_element(),
                };
                TitleBar::new()
                    .child(div().flex().items_center().children(self.start))
                    .child(div().flex().flex_1().justify_center().child(center))
                    .child(div().flex().items_center().pr(px(8.)).children(self.end))
                    .into_any_element()
            }
            false => Toolbar::new("header-bar")
                .w_full()
                .contents(self.start)
                .content(div().flex_1().children(self.title))
                .contents(
                    self.search
                        .as_ref()
                        .map(|s| search_field(s).into_any_element()),
                )
                .contents(self.end)
                .into_any_element(),
        }
    }
}

#[cfg(test)]
mod tests {
    use gpui::{
        AppContext as _, Context, Focusable as _, Modifiers, MouseButton, Pixels, Point, Render,
        TestAppContext, VisualTestContext, point,
    };

    use std::{cell::Cell, rc::Rc};

    use super::*;
    use crate::layout::Layout;

    struct Host {
        search: Option<Entity<InputState>>,
        probe: Rc<Cell<bool>>,
    }

    impl Render for Host {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let bar = HeaderBar::new()
                .title("Files")
                .start(div().w(px(40.)).child("S"))
                .end(div().w(px(40.)).child("E"));
            let bar = match &self.search {
                Some(s) => bar.search(s.clone()),
                None => bar,
            };
            let probe = self.probe.clone();
            div().size_full().child(
                div()
                    .debug_selector(|| "bar".into())
                    .on_mouse_down(MouseButton::Left, move |_, _, _| probe.set(true))
                    .child(bar),
            )
        }
    }

    fn open(
        l: Layout,
        with_search: bool,
        cx: &mut TestAppContext,
    ) -> (
        Option<Entity<InputState>>,
        Rc<Cell<bool>>,
        &mut VisualTestContext,
    ) {
        cx.update(|cx| {
            gpui_component::init(cx);
            crate::layout::set_layout(l, cx);
        });
        let probe = Rc::new(Cell::new(false));
        let host_probe = probe.clone();
        let (host, cx) = cx.add_window_view(|window, cx| Host {
            search: with_search.then(|| cx.new(|cx| InputState::new(window, cx))),
            probe: host_probe,
        });
        cx.update(|window, cx| window.draw(cx).clear(cx));
        let search = host.read_with(cx, |h, _| h.search.clone());
        (search, probe, cx)
    }

    // A press followed by motion is what makes TitleBar call start_window_move,
    // which TestPlatform implements as unimplemented!() (a panic).
    fn press_and_drift(cx: &mut VisualTestContext, at: Point<Pixels>) {
        let drift = point(at.x + px(3.), at.y);
        cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::default());
        cx.simulate_mouse_move(drift, Some(MouseButton::Left), Modifiers::default());
        cx.simulate_mouse_up(drift, MouseButton::Left, Modifiers::default());
    }

    #[gpui::test]
    fn gnome_search_press_focuses_input_without_window_drag(cx: &mut TestAppContext) {
        let (search, probe, cx) = open(Layout::Gnome, true, cx);
        let search = search.unwrap();
        // The search field is centered in the bar.
        let at = cx.debug_bounds("bar").unwrap().center();
        press_and_drift(cx, at);
        let focused = cx.update(|window, cx| search.read(cx).focus_handle(cx).is_focused(window));
        assert!(focused);
        cx.simulate_input("abc");
        assert_eq!(search.read_with(cx, |s, _| s.value()), "abc");
        // TestPlatform's start_window_move panics, so the drift above already proves no drag;
        // the probe shows the press never reaches ancestors such as TitleBar.
        assert!(!probe.get());
    }

    #[gpui::test]
    #[should_panic(expected = "not implemented")]
    fn gnome_title_area_press_moves_window(cx: &mut TestAppContext) {
        let (_, _, cx) = open(Layout::Gnome, false, cx);
        let bar = cx.debug_bounds("bar").unwrap();
        press_and_drift(cx, bar.center());
    }

    #[gpui::test]
    fn kde_bar_has_no_window_drag(cx: &mut TestAppContext) {
        let (_, _, cx) = open(Layout::Kde, true, cx);
        let bar = cx.debug_bounds("bar").unwrap();
        press_and_drift(cx, bar.center());
    }
}
