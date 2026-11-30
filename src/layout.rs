use gpui::{App, Decorations, Global, Window};
use native_theme_gpui::native_theme::{Error, Scheme, Theme, detect::detect_linux_desktop};
use native_theme_gpui::{LinuxDesktop, ThemeSubscription, apply};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Layout {
    Gnome,
    Kde,
}

impl Global for Layout {}

pub fn layout_for(desktop: LinuxDesktop) -> Layout {
    match desktop {
        LinuxDesktop::Kde => Layout::Kde,
        _ => Layout::Gnome,
    }
}

// Mutter has no xdg-decoration manager, so a Server request comes back Client: the window
// then needs our own controls whatever the layout says.
pub(crate) fn client_chrome(layout: Layout, decorations: Decorations) -> bool {
    layout == Layout::Gnome || matches!(decorations, Decorations::Client { .. })
}

pub fn layout(cx: &App) -> Layout {
    cx.try_global::<Layout>().copied().unwrap_or(Layout::Gnome)
}

pub fn set_layout(layout: Layout, cx: &mut App) {
    cx.set_global(layout);
    cx.refresh_windows();
}

pub fn init(cx: &mut App) -> native_theme_gpui::Result<()> {
    gpui_component::init(cx);
    set_layout(layout_for(detect_linux_desktop()), cx);
    apply_system_theme(cx)
}

pub fn follow_system(
    window: &mut Window,
    cx: &mut App,
) -> native_theme_gpui::Result<ThemeSubscription> {
    native_theme_gpui::on_theme_change(window, cx, |_event, _window, cx| {
        native_theme_gpui::native_theme::detect::invalidate_caches();
        if let Err(e) = apply_system_theme(cx) {
            eprintln!("the OS theme was not installed: {e}");
        }
    })
}

// Both schemes are applied so Theme::change can switch later; the OS scheme goes last.
fn apply_system_theme(cx: &mut App) -> native_theme_gpui::Result<()> {
    let theme = Theme::from_system_or_default();
    let os = theme.context().clone();
    let light = theme.resolve(&os.clone().with_scheme(Scheme::Light));
    let dark = theme.resolve(&os.clone().with_scheme(Scheme::Dark));
    let (other, shown) = if os.scheme == Scheme::Dark {
        (&light, &dark)
    } else {
        (&dark, &light)
    };
    for resolved in [other, shown] {
        apply(resolved, cx).map_err(|u| Error::InvalidTheme {
            path: u.home().into(),
            reason: u.to_string(),
        })?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use native_theme_gpui::LinuxDesktop;

    #[test]
    fn kde_maps_to_kde_everything_else_to_gnome() {
        assert_eq!(layout_for(LinuxDesktop::Kde), Layout::Kde);
        for d in [
            LinuxDesktop::Gnome,
            LinuxDesktop::Xfce,
            LinuxDesktop::Hyprland,
            LinuxDesktop::Sway,
            LinuxDesktop::LxQt,
            LinuxDesktop::Unknown,
        ] {
            assert_eq!(layout_for(d), Layout::Gnome);
        }
    }

    #[test]
    fn client_chrome_unless_kde_with_server_decorations() {
        let client = Decorations::Client {
            tiling: Default::default(),
        };
        assert!(client_chrome(Layout::Gnome, client));
        assert!(client_chrome(Layout::Gnome, Decorations::Server));
        assert!(client_chrome(Layout::Kde, client));
        assert!(!client_chrome(Layout::Kde, Decorations::Server));
    }

    #[gpui::test]
    fn set_layout_overrides(cx: &mut gpui::TestAppContext) {
        cx.update(|cx| {
            assert_eq!(layout(cx), Layout::Gnome);
            set_layout(Layout::Kde, cx);
            assert_eq!(layout(cx), Layout::Kde);
        });
    }
}
