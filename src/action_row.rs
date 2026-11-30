use gpui::{App, IntoElement, ParentElement, RenderOnce, Styled as _, Window, div, px};
use gpui_component::button::{Button, ButtonVariants as _};

use crate::layout::{Layout, layout};

pub fn ordered<T>(layout: Layout, primary: T, others: Vec<T>) -> Vec<T> {
    match layout {
        Layout::Gnome => others.into_iter().chain([primary]).collect(),
        Layout::Kde => [primary].into_iter().chain(others).collect(),
    }
}

#[derive(IntoElement)]
pub struct ActionRow {
    primary: Button,
    secondary: Vec<Button>,
}

impl ActionRow {
    pub fn new(primary: Button) -> Self {
        Self {
            primary,
            secondary: Vec::new(),
        }
    }

    pub fn secondary(mut self, button: Button) -> Self {
        self.secondary.push(button);
        self
    }
}

impl RenderOnce for ActionRow {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        div().flex().justify_end().gap(px(8.)).children(ordered(
            layout(cx),
            self.primary.primary(),
            self.secondary,
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn order_per_layout() {
        assert_eq!(
            ordered(Layout::Gnome, "ok", vec!["cancel"]),
            vec!["cancel", "ok"]
        );
        assert_eq!(
            ordered(Layout::Kde, "ok", vec!["cancel"]),
            vec!["ok", "cancel"]
        );
    }

    struct Host;

    impl gpui::Render for Host {
        fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
            ActionRow::new(Button::new("ok").label("OK"))
                .secondary(Button::new("cancel").label("Cancel"))
        }
    }

    #[gpui::test]
    fn renders_in_both_layouts(cx: &mut gpui::TestAppContext) {
        cx.update(gpui_component::init);
        let (_, cx) = cx.add_window_view(|_, _| Host);
        for l in [Layout::Gnome, Layout::Kde] {
            cx.update(|_, cx| crate::layout::set_layout(l, cx));
            cx.update(|window, cx| {
                window.refresh();
                let frame = window.draw(cx);
                frame.clear(cx);
            });
        }
    }
}
