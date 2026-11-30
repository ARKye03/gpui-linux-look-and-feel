use gpui::{App, Global, Window};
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

pub fn layout(cx: &App) -> Layout {
    cx.try_global::<Layout>().copied().unwrap_or(Layout::Gnome)
}

pub fn set_layout(layout: Layout, cx: &mut App) {
    cx.set_global(layout);
    cx.refresh_windows();
}

pub fn init(cx: &mut App) -> native_theme_gpui::Result<()> {
    gpui_component::init(cx);
    apply_system_theme(cx)?;
    set_layout(layout_for(detect_linux_desktop()), cx);
    Ok(())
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

    #[gpui::test]
    fn set_layout_overrides(cx: &mut gpui::TestAppContext) {
        cx.update(|cx| {
            assert_eq!(layout(cx), Layout::Gnome);
            set_layout(Layout::Kde, cx);
            assert_eq!(layout(cx), Layout::Kde);
        });
    }
}
