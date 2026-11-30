use std::{
    collections::{HashMap, VecDeque},
    time::{Duration, Instant},
};

use gpui::{
    App, Context, Entity, Global, IntoElement, ParentElement as _, Render, SharedString,
    Styled as _, Task, WeakEntity, Window, WindowId, div, px,
};
use gpui_component::{
    ActiveTheme as _, IconName, Sizable as _,
    alert::Alert,
    button::{Button, ButtonVariants as _},
    h_flex,
};

use crate::layout::{Layout, layout};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Toast {
    pub message: SharedString,
    pub timeout: Option<Duration>,
}

impl Toast {
    pub fn new(message: impl Into<SharedString>) -> Self {
        Self {
            message: message.into(),
            timeout: Some(Duration::from_secs(5)),
        }
    }
}

#[derive(Default)]
pub struct ToastQueue {
    items: VecDeque<Toast>,
    started: Option<Instant>,
}

impl ToastQueue {
    pub fn push(&mut self, toast: Toast, now: Instant) {
        if self.items.is_empty() {
            self.started = Some(now);
        }
        self.items.push_back(toast);
    }

    pub fn current(&self) -> Option<&Toast> {
        self.items.front()
    }

    pub fn dismiss(&mut self, now: Instant) {
        self.items.pop_front();
        self.started = Some(now);
    }

    pub fn tick(&mut self, now: Instant) {
        if self.deadline().is_some_and(|d| now >= d) {
            self.dismiss(now);
        }
    }

    pub fn deadline(&self) -> Option<Instant> {
        Some(self.started? + self.current()?.timeout?)
    }
}

#[derive(Default)]
pub struct ToastHost {
    queue: ToastQueue,
    timer: Option<Task<()>>,
}

impl ToastHost {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn current(&self) -> Option<&Toast> {
        self.queue.current()
    }

    pub fn show(&mut self, toast: Toast, cx: &mut Context<Self>) {
        let now = cx.background_executor().now();
        self.queue.push(toast, now);
        self.arm(cx);
        cx.notify();
    }

    pub fn dismiss(&mut self, cx: &mut Context<Self>) {
        let now = cx.background_executor().now();
        self.queue.dismiss(now);
        self.arm(cx);
        cx.notify();
    }

    // Uses the executor clock, not Instant::now, so tests can advance time.
    fn arm(&mut self, cx: &mut Context<Self>) {
        self.timer = None;
        let Some(deadline) = self.queue.deadline() else {
            return;
        };
        let executor = cx.background_executor().clone();
        let wait = deadline.saturating_duration_since(executor.now());
        self.timer = Some(cx.spawn(async move |this, cx| {
            executor.timer(wait).await;
            this.update(cx, |host, cx| {
                host.queue.tick(cx.background_executor().now());
                host.arm(cx);
                cx.notify();
            })
            .ok();
        }));
    }
}

impl Render for ToastHost {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let Some(toast) = self.queue.current() else {
            return div().into_any_element();
        };
        let this = cx.entity();
        let close = move |_: &_, _: &mut Window, cx: &mut App| {
            this.update(cx, |host, cx| host.dismiss(cx));
        };
        match layout(cx) {
            Layout::Gnome => div()
                .absolute()
                .bottom(px(24.))
                .left_0()
                .right_0()
                .flex()
                .justify_center()
                .child(
                    h_flex()
                        .gap_2()
                        .items_center()
                        .pl_4()
                        .pr_2()
                        .py_2()
                        .rounded_full()
                        .bg(cx.theme().popover)
                        .text_color(cx.theme().popover_foreground)
                        .border_1()
                        .border_color(cx.theme().border)
                        .shadow_md()
                        .child(toast.message.clone())
                        .child(
                            Button::new("toast-close")
                                .ghost()
                                .xsmall()
                                .icon(IconName::Close)
                                .on_click(close),
                        ),
                )
                .into_any_element(),
            Layout::Kde => Alert::info("toast", toast.message.clone())
                .banner()
                .on_close(close)
                .into_any_element(),
        }
    }
}

#[derive(Default)]
struct ToastHosts(HashMap<WindowId, WeakEntity<ToastHost>>);

impl Global for ToastHosts {}

pub fn register(window: &Window, host: &Entity<ToastHost>, cx: &mut App) {
    let hosts = &mut cx.default_global::<ToastHosts>().0;
    hosts.retain(|_, h| h.upgrade().is_some());
    hosts.insert(window.window_handle().window_id(), host.downgrade());
}

pub fn toast(window: &mut Window, cx: &mut App, toast: Toast) {
    let host = cx
        .try_global::<ToastHosts>()
        .and_then(|hosts| hosts.0.get(&window.window_handle().window_id()))
        .and_then(WeakEntity::upgrade);
    if let Some(host) = host {
        host.update(cx, |host, cx| host.show(toast, cx));
    }
}

#[cfg(test)]
mod tests {
    use gpui::{AppContext as _, InteractiveElement as _, TestAppContext};

    use super::*;

    const T: Duration = Duration::from_secs(5);

    fn names(q: &ToastQueue) -> Option<&str> {
        q.current().map(|t| t.message.as_ref())
    }

    #[test]
    fn shows_one_at_a_time() {
        let now = Instant::now();
        let mut q = ToastQueue::default();
        for m in ["a", "b", "c"] {
            q.push(Toast::new(m), now);
        }
        assert_eq!(names(&q), Some("a"));
        q.tick(now + T - Duration::from_millis(1));
        assert_eq!(names(&q), Some("a"));
        q.tick(now + T);
        assert_eq!(names(&q), Some("b"));
        // The next toast's timeout starts when it appears.
        q.tick(now + T + T - Duration::from_millis(1));
        assert_eq!(names(&q), Some("b"));
        q.tick(now + T + T);
        assert_eq!(names(&q), Some("c"));
        q.tick(now + T * 3);
        assert_eq!(names(&q), None);
    }

    #[test]
    fn dismiss_advances() {
        let now = Instant::now();
        let mut q = ToastQueue::default();
        q.push(Toast::new("a"), now);
        q.push(Toast::new("b"), now);
        q.dismiss(now + Duration::from_secs(1));
        assert_eq!(names(&q), Some("b"));
        assert_eq!(q.deadline(), Some(now + Duration::from_secs(1) + T));
        q.dismiss(now);
        assert_eq!(names(&q), None);
    }

    #[test]
    fn none_timeout_never_expires() {
        let now = Instant::now();
        let mut q = ToastQueue::default();
        q.push(
            Toast {
                timeout: None,
                ..Toast::new("sticky")
            },
            now,
        );
        q.push(Toast::new("next"), now);
        q.tick(now + Duration::from_secs(3600));
        assert_eq!(names(&q), Some("sticky"));
        assert_eq!(q.deadline(), None);
    }

    fn host_msg(host: &Entity<ToastHost>, cx: &mut gpui::VisualTestContext) -> Option<String> {
        host.read_with(cx, |h, _| h.current().map(|t| t.message.to_string()))
    }

    #[gpui::test]
    fn host_timeout_expires_and_next_shows(cx: &mut TestAppContext) {
        cx.update(gpui_component::init);
        let (host, cx) = cx.add_window_view(|_, _| ToastHost::new());
        host.update(cx, |h, cx| {
            h.show(Toast::new("a"), cx);
            h.show(Toast::new("b"), cx);
            h.show(Toast::new("c"), cx);
        });
        assert_eq!(host_msg(&host, cx).as_deref(), Some("a"));
        cx.executor().advance_clock(T - Duration::from_millis(1));
        cx.run_until_parked();
        assert_eq!(host_msg(&host, cx).as_deref(), Some("a"));
        cx.executor().advance_clock(Duration::from_millis(1));
        cx.run_until_parked();
        assert_eq!(host_msg(&host, cx).as_deref(), Some("b"));
        cx.executor().advance_clock(T);
        cx.run_until_parked();
        assert_eq!(host_msg(&host, cx).as_deref(), Some("c"));
    }

    struct Wrap(Entity<ToastHost>);

    impl Render for Wrap {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div()
                .relative()
                .size_full()
                .debug_selector(|| "wrap".into())
                .child(self.0.clone())
        }
    }

    fn open_wrapped(
        l: Layout,
        cx: &mut TestAppContext,
    ) -> (Entity<ToastHost>, &mut gpui::VisualTestContext) {
        cx.update(|cx| {
            gpui_component::init(cx);
            crate::layout::set_layout(l, cx);
        });
        let (wrap, cx) = cx.add_window_view(|_, cx| Wrap(cx.new(|_| ToastHost::new())));
        let host = wrap.read_with(cx, |w, _| w.0.clone());
        host.update(cx, |h, cx| {
            h.show(Toast::new("a"), cx);
            h.show(Toast::new("b"), cx);
        });
        cx.update(|window, cx| window.draw(cx).clear(cx));
        (host, cx)
    }

    // The close control sits at the right end of the toast, so a real click
    // sweeping the right half of the toast row must dismiss it there and nowhere left of center.
    fn click_sweep_dismisses(
        host: &Entity<ToastHost>,
        cx: &mut gpui::VisualTestContext,
        l: Layout,
    ) -> f32 {
        let wrap = cx.debug_bounds("wrap").unwrap();
        let (y0, y1) = match l {
            Layout::Gnome => (wrap.bottom() - px(70.), wrap.bottom()),
            Layout::Kde => (wrap.top(), wrap.top() + px(60.)),
        };
        let mut y = y0;
        while y < y1 {
            let mut x = wrap.right() - px(2.);
            while x > wrap.center().x {
                cx.simulate_click(gpui::point(x, y), gpui::Modifiers::default());
                if host_msg(host, cx).as_deref() == Some("b") {
                    return f32::from(x);
                }
                x -= px(6.);
            }
            y += px(4.);
        }
        panic!("no click dismissed the toast");
    }

    #[gpui::test]
    fn gnome_close_button_click_dismisses(cx: &mut TestAppContext) {
        let (host, cx) = open_wrapped(Layout::Gnome, cx);
        assert_eq!(host_msg(&host, cx).as_deref(), Some("a"));
        click_sweep_dismisses(&host, cx, Layout::Gnome);
    }

    #[gpui::test]
    fn kde_alert_close_click_dismisses(cx: &mut TestAppContext) {
        let (host, cx) = open_wrapped(Layout::Kde, cx);
        assert_eq!(host_msg(&host, cx).as_deref(), Some("a"));
        let x = click_sweep_dismisses(&host, cx, Layout::Kde);
        let wrap = cx.debug_bounds("wrap").unwrap();
        assert!(
            x > f32::from(wrap.right() - px(60.)),
            "close at the right edge, got {x}"
        );
    }

    #[gpui::test]
    fn dismissing_early_cancels_the_old_timer(cx: &mut TestAppContext) {
        cx.update(gpui_component::init);
        let (host, cx) = cx.add_window_view(|_, _| ToastHost::new());
        host.update(cx, |h, cx| {
            h.show(Toast::new("a"), cx);
            h.show(Toast::new("b"), cx);
        });
        cx.executor().advance_clock(Duration::from_secs(2));
        host.update(cx, |h, cx| h.dismiss(cx));
        cx.executor().advance_clock(Duration::from_millis(3500));
        cx.run_until_parked();
        assert_eq!(host_msg(&host, cx).as_deref(), Some("b"));
        cx.executor().advance_clock(Duration::from_millis(1500));
        cx.run_until_parked();
        assert_eq!(host_msg(&host, cx), None);
    }

    #[gpui::test]
    fn register_prunes_dead_hosts(cx: &mut TestAppContext) {
        let w1 = cx.add_window(|_, _| ToastHost::new());
        let w2 = cx.add_window(|_, _| ToastHost::new());
        let orphan = cx.new(|_| ToastHost::new());
        w1.update(cx, |_, window, cx| register(window, &orphan, cx))
            .unwrap();
        drop(orphan);
        let live = cx.new(|_| ToastHost::new());
        w2.update(cx, |_, window, cx| register(window, &live, cx))
            .unwrap();
        assert_eq!(cx.update(|cx| cx.global::<ToastHosts>().0.len()), 1);
    }

    #[gpui::test]
    fn toast_routes_to_registered_host_and_ignores_unregistered(cx: &mut TestAppContext) {
        cx.update(gpui_component::init);
        let (host, cx) = cx.add_window_view(|_, _| ToastHost::new());
        cx.update(|window, cx| toast(window, cx, Toast::new("lost")));
        assert_eq!(host_msg(&host, cx), None);
        cx.update(|window, cx| {
            register(window, &host, cx);
            toast(window, cx, Toast::new("hi"));
        });
        assert_eq!(host_msg(&host, cx).as_deref(), Some("hi"));
    }
}
