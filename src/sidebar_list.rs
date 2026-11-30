use gpui::{
    Context, EventEmitter, ImageSource, IntoElement, Modifiers, Render, SharedString, Styled as _,
    Window, img, px,
};
use gpui_component::sidebar::{Sidebar, SidebarMenu, SidebarMenuItem};

use crate::selection::{Selection, SelectionMode};

pub struct SelectionChanged(pub Vec<usize>);

pub struct SidebarList {
    rows: Vec<(Option<ImageSource>, SharedString)>,
    selection: Selection,
}

impl EventEmitter<SelectionChanged> for SidebarList {}

impl SidebarList {
    pub fn new(rows: Vec<(Option<ImageSource>, SharedString)>, mode: SelectionMode) -> Self {
        Self {
            rows,
            selection: Selection::new(mode),
        }
    }

    pub fn selected(&self) -> Vec<usize> {
        self.selection.selected()
    }

    pub fn set_rows(
        &mut self,
        rows: Vec<(Option<ImageSource>, SharedString)>,
        cx: &mut Context<Self>,
    ) {
        self.rows = rows;
        let before = self.selection.selected();
        self.selection.retain_below(self.rows.len());
        let after = self.selection.selected();
        if after != before {
            cx.emit(SelectionChanged(after));
        }
        cx.notify();
    }

    pub fn click(&mut self, index: usize, modifiers: Modifiers, cx: &mut Context<Self>) {
        let before = self.selection.selected();
        self.selection.click(index, modifiers, self.rows.len());
        let after = self.selection.selected();
        if after != before {
            cx.emit(SelectionChanged(after));
            cx.notify();
        }
    }
}

impl Render for SidebarList {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let this = cx.entity();
        let items = self.rows.iter().enumerate().map(|(ix, (icon, label))| {
            let this = this.clone();
            let mut item = SidebarMenuItem::new(label.clone())
                .active(self.selection.is_selected(ix))
                .on_click(move |ev, _, cx| {
                    this.update(cx, |list, cx| list.click(ix, ev.modifiers(), cx));
                });
            // SidebarMenuItem::icon only takes SVG icons, so bitmap icons go in the suffix slot.
            if let Some(icon) = icon.clone() {
                item = item.suffix(move |_, _| img(icon.clone()).size(px(16.)));
            }
            item
        });
        Sidebar::<SidebarMenu>::new("sidebar-list").child(SidebarMenu::new().children(items))
    }
}

#[cfg(test)]
mod tests {
    use std::{cell::RefCell, rc::Rc};

    use gpui::AppContext as _;

    use super::*;

    fn rows() -> Vec<(Option<ImageSource>, SharedString)> {
        ["a", "b", "c"].map(|l| (None, l.into())).to_vec()
    }

    #[gpui::test]
    fn click_emits_selection_changed(cx: &mut gpui::TestAppContext) {
        let list = cx.new(|_| SidebarList::new(rows(), SelectionMode::Multi));
        let seen = Rc::new(RefCell::new(Vec::new()));
        let s = seen.clone();
        cx.update(|cx| {
            cx.subscribe(&list, move |_, e: &SelectionChanged, _| {
                s.borrow_mut().push(e.0.clone())
            })
            .detach();
        });
        list.update(cx, |l, cx| l.click(1, Modifiers::default(), cx));
        list.update(cx, |l, cx| l.click(1, Modifiers::default(), cx));
        list.update(cx, |l, cx| {
            l.click(
                2,
                Modifiers {
                    control: true,
                    ..Default::default()
                },
                cx,
            )
        });
        assert_eq!(*seen.borrow(), vec![vec![1], vec![1, 2]]);
    }

    #[gpui::test]
    fn set_rows_prunes_stale_selection(cx: &mut gpui::TestAppContext) {
        let list = cx.new(|_| SidebarList::new(rows(), SelectionMode::Multi));
        let seen = Rc::new(RefCell::new(Vec::new()));
        let s = seen.clone();
        cx.update(|cx| {
            cx.subscribe(&list, move |_, e: &SelectionChanged, _| {
                s.borrow_mut().push(e.0.clone())
            })
            .detach();
        });
        list.update(cx, |l, cx| l.click(2, Modifiers::default(), cx));
        list.update(cx, |l, cx| l.set_rows(rows()[..2].to_vec(), cx));
        assert!(list.read_with(cx, |l, _| l.selected()).is_empty());
        assert_eq!(*seen.borrow(), vec![vec![2], vec![]]);
        list.update(cx, |l, cx| l.set_rows(rows()[..1].to_vec(), cx));
        assert_eq!(seen.borrow().len(), 2);
    }

    #[gpui::test]
    fn renders_icon_rows_and_handles_real_clicks(cx: &mut gpui::TestAppContext) {
        cx.update(gpui_component::init);
        let icon = ImageSource::Custom(std::sync::Arc::new(|_, _| None));
        let rows = ["a", "b", "c"]
            .map(|l| (Some(icon.clone()), l.into()))
            .to_vec();
        let (list, cx) = cx.add_window_view(|_, _| SidebarList::new(rows, SelectionMode::Multi));
        cx.run_until_parked();
        let click = |cx: &mut gpui::VisualTestContext, y: f32, m: Modifiers| {
            cx.simulate_click(gpui::point(px(40.), px(y)), m);
            list.read_with(cx, |l, _| l.selected())
        };
        assert_eq!(click(cx, 20., Modifiers::default()), vec![0]);
        assert_eq!(click(cx, 55., Modifiers::default()), vec![1]);
        assert_eq!(
            click(
                cx,
                90.,
                Modifiers {
                    control: true,
                    ..Default::default()
                }
            ),
            vec![1, 2]
        );
    }

    #[gpui::test]
    fn renders(cx: &mut gpui::TestAppContext) {
        cx.update(gpui_component::init);
        let (list, cx) = cx.add_window_view(|_, _| SidebarList::new(rows(), SelectionMode::Single));
        cx.run_until_parked();
        list.update(cx, |l, cx| l.click(0, Modifiers::default(), cx));
        cx.run_until_parked();
        assert_eq!(list.read_with(cx, |l, _| l.selected()), vec![0]);
    }
}
