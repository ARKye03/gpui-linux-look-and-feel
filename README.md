# gpui-linux-look-and-feel

Make a [GPUI](https://gpui.rs) app look native on GNOME and KDE. Linux only.

On GNOME you get a client-side header bar and in-window toasts; on KDE, a server-side title bar, toolbar and message bar. The layout is picked from the running desktop, and `set_layout` switches it live. Colors follow the system light/dark theme where the desktop lets it be watched.

## Parts

- `AppWindow`: header + sidebar + content scaffold; `window_options(cx)` for the matching decorations
- `HeaderBar`: title, start/end slots, search field that does not drag the window
- `SidebarList`: single or multi selection, emits `SelectionChanged`
- `ToggleChip`, `EmptyState`, `ActionRow` (primary button last on GNOME, first on KDE)
- `toast(window, cx, Toast::new(..))`: per-window toast / message bar
- `app_icon(name, size)`: freedesktop icon lookup

## Pins

Use these exact versions, or the crate's re-exports (`gpui`, `gpui_component`, `native_theme_gpui`), so only one copy of each gets built:

```toml
gpui = { package = "gpui-pre", version = "=0.3.12" }
gpui-platform = { package = "gpui-pre-platform", version = "=0.3.12" } # gpui_platform::application()
gpui-component = "0.10"
gpui-kit-assets = "0.10" # icons for window controls and toast close
native-theme-gpui = { version = "0.8", features = ["native", "watch"] }
```

Bump them together, never one alone.

## Usage

```rust
use gpui_kit_assets::Assets;
use gpui_linux_look_and_feel::{
    AppWindow, HeaderBar, SelectionMode, SidebarList,
    gpui::{AnyView, App, AppContext as _},
    gpui_component::{Root, input::InputState},
    init, window_options,
};

fn main() {
    gpui_platform::application().with_assets(Assets).run(|cx: &mut App| {
        if let Err(e) = init(cx) {
            eprintln!("theme not applied: {e}"); // layout is still set
        }
        let opened = cx.open_window(window_options(cx), |window, cx| {
            let search = cx.new(|cx| InputState::new(window, cx));
            let rows = vec![(None, "Inbox".into())];
            let sidebar = cx.new(|_| SidebarList::new(rows, SelectionMode::Multi));
            let app = cx.new(|cx| {
                AppWindow::new(window, cx) // also follows the system theme
                    .header(move |_, _| HeaderBar::new().title("App").search(search.clone()))
                    .sidebar(AnyView::from(sidebar))
            });
            cx.new(|cx| Root::new(app, window, cx))
        });
        if let Err(e) = opened {
            eprintln!("could not open the window: {e}");
            cx.quit();
        }
    });
}
```

Full example: `cargo run --example gallery`.

## Notes

- Register an asset source (`with_assets(Assets)` above); gpui-component ships none, so icons render blank without it.
- `AppWindow::new` calls `follow_system`; don't call it again. Without `AppWindow`, call `follow_system(window, cx)` yourself and keep the subscription.
- Without `AppWindow`, `toast` does nothing until you create a `ToastHost`, call `register_toast_host(window, &host, cx)` and render it.
- Open the window with `window_options(cx)`; window controls and drag come from `TitleBar`.
- A window the compositor gives client-side decorations (e.g. `set_layout(Layout::Kde)` on GNOME Wayland) always gets the GNOME header bar, so it keeps its controls. Toast placement still follows the layout.
- GNOME `HeaderBar` shows the search field instead of the title when one is set.
- `SidebarList` bitmap icons render trailing (gpui-component only takes SVG icons for the leading slot).
