use gpui::{
    AnyView, App, AppContext as _, Context, Entity, IntoElement, ParentElement as _, Render,
    Styled as _, Subscription, Window, WindowDecorations, WindowOptions, div,
};
use gpui_component::{TitleBar, h_flex, v_flex, window_border};
use native_theme_gpui::ThemeSubscription;

use crate::{
    header_bar::HeaderBar,
    layout::{Layout, client_chrome, follow_system, layout},
    toast::{ToastHost, register},
};

fn decorations_for(l: Layout) -> WindowDecorations {
    match l {
        Layout::Gnome => WindowDecorations::Client,
        Layout::Kde => WindowDecorations::Server,
    }
}

// TitleBar::window_options leaves window_decorations None, which GPUI opens as Server.
pub fn window_options(cx: &App) -> WindowOptions {
    match layout(cx) {
        Layout::Gnome => WindowOptions {
            window_decorations: Some(WindowDecorations::Client),
            ..TitleBar::window_options()
        },
        Layout::Kde => WindowOptions {
            window_decorations: Some(WindowDecorations::Server),
            ..Default::default()
        },
    }
}

type HeaderFn = Box<dyn Fn(&mut Window, &mut App) -> HeaderBar>;

pub struct AppWindow {
    header: Option<HeaderFn>,
    sidebar: Option<AnyView>,
    content: Option<AnyView>,
    toasts: Entity<ToastHost>,
    decorations: WindowDecorations,
    _layout: Subscription,
    _theme: Option<ThemeSubscription>,
}

impl AppWindow {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let toasts = cx.new(|_| ToastHost::new());
        register(window, &toasts, cx);
        let theme = follow_system(window, cx)
            .inspect_err(|e| eprintln!("the OS theme will not be followed: {e}"))
            .ok();
        let decorations = decorations_for(layout(cx));
        window.request_decorations(decorations);
        let _layout = cx.observe_global_in::<Layout>(window, |this, window, cx| {
            this.decorations = decorations_for(layout(cx));
            window.request_decorations(this.decorations);
        });
        Self {
            header: None,
            sidebar: None,
            content: None,
            toasts,
            decorations,
            _layout,
            _theme: theme,
        }
    }

    // A closure because HeaderBar holds elements that render once, and the window re-renders.
    pub fn header(mut self, header: impl Fn(&mut Window, &mut App) -> HeaderBar + 'static) -> Self {
        self.header = Some(Box::new(header));
        self
    }

    pub fn sidebar(mut self, sidebar: impl Into<AnyView>) -> Self {
        self.sidebar = Some(sidebar.into());
        self
    }

    pub fn content(mut self, content: impl Into<AnyView>) -> Self {
        self.content = Some(content.into());
        self
    }
}

impl Render for AppWindow {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let header = self.header.as_ref().map(|h| h(window, cx));
        // Client decorations: without a HeaderBar the window would have no controls.
        let header = match client_chrome(layout(cx), window.window_decorations()) {
            true => Some(header.unwrap_or_default()),
            false => header,
        };
        let body = h_flex().flex_1().min_h_0().children(self.sidebar.clone());
        let main = match layout(cx) {
            Layout::Gnome => div()
                .relative()
                .flex_1()
                .h_full()
                .children(self.content.clone())
                .child(self.toasts.clone()),
            Layout::Kde => v_flex()
                .flex_1()
                .h_full()
                .child(self.toasts.clone())
                .child(div().flex_1().min_h_0().children(self.content.clone())),
        };
        let inner = v_flex()
            .size_full()
            .children(header)
            .child(body.child(main));
        // Both layouts share window_border's element id, so keyed state survives a switch.
        window_border().child(inner)
    }
}

#[cfg(test)]
mod tests {
    use gpui::{TestAppContext, WindowHandle, px};
    use gpui_component::Root;

    use super::*;
    use crate::layout::set_layout;

    fn open(l: Layout, cx: &mut TestAppContext) -> (Entity<AppWindow>, WindowHandle<Root>) {
        cx.update(|cx| {
            gpui_component::init(cx);
            set_layout(l, cx);
        });
        let mut app = None;
        let handle = cx.add_window(|window, cx| {
            let view = cx.new(|cx| AppWindow::new(window, cx));
            app = Some(view.clone());
            Root::new(view, window, cx)
        });
        (app.unwrap(), handle)
    }

    fn draw(handle: WindowHandle<Root>, cx: &mut TestAppContext) {
        cx.update(|cx| cx.update_window(handle.into(), |_, window, cx| window.draw(cx).clear(cx)))
            .unwrap();
    }

    // TestWindow keeps PlatformWindow's no-op request_decorations, so the stored state is checked.
    fn switch_and_check(from: Layout, to: Layout, cx: &mut TestAppContext) {
        let (app, handle) = open(from, cx);
        draw(handle, cx);
        assert_eq!(
            app.read_with(cx, |a, _| a.decorations),
            decorations_for(from)
        );
        cx.update(|cx| set_layout(to, cx));
        cx.run_until_parked();
        assert_eq!(app.read_with(cx, |a, _| a.decorations), decorations_for(to));
        draw(handle, cx);
    }

    #[gpui::test]
    fn scaffold_gnome_to_kde_requests_server_decorations(cx: &mut TestAppContext) {
        switch_and_check(Layout::Gnome, Layout::Kde, cx);
    }

    #[gpui::test]
    fn scaffold_kde_to_gnome_requests_client_decorations(cx: &mut TestAppContext) {
        switch_and_check(Layout::Kde, Layout::Gnome, cx);
    }

    #[gpui::test]
    fn scaffold_toast_reaches_its_host(cx: &mut TestAppContext) {
        let (app, handle) = open(Layout::Gnome, cx);
        handle
            .update(cx, |_, window, cx| {
                crate::toast::toast(window, cx, crate::Toast::new("hi"))
            })
            .unwrap();
        let shown = app.read_with(cx, |a, cx| {
            a.toasts.read(cx).current().map(|t| t.message.clone())
        });
        assert_eq!(shown.as_deref(), Some("hi"));
    }

    fn press_and_drift_top(l: Layout, cx: &mut TestAppContext) {
        let (_, handle) = open(l, cx);
        let cx = &mut gpui::VisualTestContext::from_window(handle.into(), cx);
        cx.update(|window, cx| window.draw(cx).clear(cx));
        let (at, drift) = (
            gpui::point(px(200.), px(10.)),
            gpui::point(px(203.), px(10.)),
        );
        cx.simulate_mouse_down(at, gpui::MouseButton::Left, gpui::Modifiers::default());
        cx.simulate_mouse_move(
            drift,
            Some(gpui::MouseButton::Left),
            gpui::Modifiers::default(),
        );
    }

    // TestPlatform's start_window_move is unimplemented!(), so the panic proves a TitleBar drag.
    #[gpui::test]
    #[should_panic(expected = "not implemented")]
    fn scaffold_gnome_without_header_still_has_title_bar(cx: &mut TestAppContext) {
        press_and_drift_top(Layout::Gnome, cx);
    }

    // TestWindow reports Server decorations, so KDE gets no TitleBar.
    #[gpui::test]
    fn scaffold_kde_with_server_decorations_has_no_title_bar(cx: &mut TestAppContext) {
        press_and_drift_top(Layout::Kde, cx);
    }

    #[gpui::test]
    fn scaffold_window_options_match_layout(cx: &mut TestAppContext) {
        cx.update(|cx| {
            set_layout(Layout::Gnome, cx);
            assert_eq!(
                window_options(cx).window_decorations,
                Some(WindowDecorations::Client)
            );
            set_layout(Layout::Kde, cx);
            assert_eq!(
                window_options(cx).window_decorations,
                Some(WindowDecorations::Server)
            );
        });
    }
}
