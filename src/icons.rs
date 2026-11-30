use gpui::ImageSource;
use native_theme_gpui::icons::into_image_source;
use native_theme_gpui::native_theme::icons::load_custom_icon_in;
use native_theme_gpui::{IconProvider, IconSet};
use std::borrow::Cow;

#[derive(Debug)]
struct NamedIcon<'a>(&'a str);

impl IconProvider for NamedIcon<'_> {
    fn icon_name(&self, set: IconSet) -> Option<&str> {
        (set == IconSet::Freedesktop).then_some(self.0)
    }

    fn icon_svg(&self, _set: IconSet) -> Option<Cow<'static, [u8]>> {
        None
    }
}

/// Looks up a freedesktop icon by name in the system icon theme. `None` if missing.
pub fn app_icon(name: &str, size: u32) -> Option<ImageSource> {
    let data = load_custom_icon_in(
        &NamedIcon(name),
        IconSet::Freedesktop,
        None,
        None,
        Some(size),
    )?;
    into_image_source(data, None, Some(size))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unknown_name_is_none() {
        assert!(app_icon("no-such-icon-xyz", 48).is_none());
    }

    #[test]
    #[ignore = "needs an installed icon theme"]
    fn known_name_loads() {
        assert!(app_icon("folder", 48).is_some());
    }
}
