use gpui::{App, ElementId, IntoElement, RenderOnce, SharedString, Window, px};
use gpui_component::button::{Button, ButtonVariants as _};

type Handler = Box<dyn Fn(bool, &mut Window, &mut App)>;

#[derive(IntoElement)]
pub struct ToggleChip {
    id: ElementId,
    label: SharedString,
    selected: bool,
    on_toggle: Option<Handler>,
}

impl ToggleChip {
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            selected: false,
            on_toggle: None,
        }
    }

    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    pub fn on_toggle(mut self, handler: impl Fn(bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_toggle = Some(Box::new(handler));
        self
    }
}

impl RenderOnce for ToggleChip {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let selected = self.selected;
        let button = Button::new(self.id)
            .label(self.label)
            .rounded(px(999.))
            .toggled(selected);
        let button = if selected {
            button.primary()
        } else {
            button.secondary()
        };
        match self.on_toggle {
            Some(handler) => button.on_click(move |_, window, cx| handler(!selected, window, cx)),
            None => button,
        }
    }
}

#[cfg(test)]
mod tests {
    use std::{cell::RefCell, rc::Rc};

    use gpui::{
        Context, InteractiveElement as _, Modifiers, ParentElement as _, Render, Styled as _,
        TestAppContext, div,
    };

    use super::*;

    struct Host {
        selected: bool,
        seen: Rc<RefCell<Vec<bool>>>,
    }

    impl Render for Host {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let seen = self.seen.clone();
            div().flex().items_start().child(
                div().debug_selector(|| "chip".into()).child(
                    ToggleChip::new("chip", "Photos")
                        .selected(self.selected)
                        .on_toggle(move |v, _, _| seen.borrow_mut().push(v)),
                ),
            )
        }
    }

    fn click_chip(selected: bool, cx: &mut TestAppContext) -> Vec<bool> {
        cx.update(gpui_component::init);
        let seen = Rc::new(RefCell::new(Vec::new()));
        let host_seen = seen.clone();
        let (_, cx) = cx.add_window_view(|_, _| Host {
            selected,
            seen: host_seen,
        });
        cx.update(|window, cx| window.draw(cx).clear(cx));
        let center = cx.debug_bounds("chip").unwrap().center();
        cx.simulate_click(center, Modifiers::none());
        seen.take()
    }

    #[gpui::test]
    fn click_reports_new_state(cx: &mut TestAppContext) {
        assert_eq!(click_chip(false, cx), vec![true]);
    }

    #[gpui::test]
    fn click_when_selected_reports_false(cx: &mut TestAppContext) {
        assert_eq!(click_chip(true, cx), vec![false]);
    }
}
