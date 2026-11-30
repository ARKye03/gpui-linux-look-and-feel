use gpui::{
    App, ImageSource, IntoElement, ParentElement as _, RenderOnce, SharedString, Styled as _,
    Window, img, px,
};
use gpui_component::{
    button::Button,
    empty::{Empty, EmptyContent, EmptyDescription, EmptyHeader, EmptyMedia, EmptyTitle},
};

#[derive(IntoElement)]
pub struct EmptyState {
    title: SharedString,
    icon: Option<ImageSource>,
    description: Option<SharedString>,
    action: Option<Button>,
}

impl EmptyState {
    pub fn new(title: impl Into<SharedString>) -> Self {
        Self {
            title: title.into(),
            icon: None,
            description: None,
            action: None,
        }
    }

    pub fn icon(mut self, icon: impl Into<ImageSource>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    pub fn action(mut self, action: Button) -> Self {
        self.action = Some(action);
        self
    }
}

impl RenderOnce for EmptyState {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let mut header = EmptyHeader::new().title(EmptyTitle::new().child(self.title));
        if let Some(icon) = self.icon {
            header = header.media(EmptyMedia::new().child(img(icon).size(px(48.))));
        }
        if let Some(description) = self.description {
            header = header.description(EmptyDescription::new().child(description));
        }
        let mut empty = Empty::new().header(header);
        if let Some(action) = self.action {
            empty = empty.content(EmptyContent::new().child(action));
        }
        empty
    }
}

#[cfg(test)]
mod tests {
    use gpui::{Context, Render, TestAppContext};

    use super::*;

    struct Host;

    impl Render for Host {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            EmptyState::new("No results")
                .description("Try another search")
                .action(Button::new("retry").label("Retry"))
        }
    }

    #[gpui::test]
    fn renders(cx: &mut TestAppContext) {
        cx.update(gpui_component::init);
        let (_, cx) = cx.add_window_view(|_, _| Host);
        cx.update(|window, cx| window.draw(cx).clear(cx));
    }
}
