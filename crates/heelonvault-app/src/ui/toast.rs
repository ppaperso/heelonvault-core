//! The one way to build a toast, so that every message of the application looks and behaves
//! the same: the look comes from `05-toasts-tooltips.css` only, and the text is always plain.
//!
//! `AdwToast` parses its title as Pango markup by default. Toasts carry user data (secret and
//! vault names), so a secret called "R&D" would show an empty toast: markup is turned off here.

use libadwaita as adw;

/// A toast showing `message` as plain text.
pub fn plain(message: &str) -> adw::Toast {
    let toast = adw::Toast::new(message);
    toast.set_use_markup(false);
    toast
}

/// A toast with one action button (`button_label`) that activates `action_name`
/// (e.g. `win.show-trash`).
pub fn with_action(message: &str, button_label: &str, action_name: &str) -> adw::Toast {
    let toast = plain(message);
    toast.set_button_label(Some(button_label));
    toast.set_action_name(Some(action_name));
    toast
}

#[cfg(test)]
pub(crate) mod tests {
    use gtk4::prelude::*;
    use libadwaita as adw;

    fn luminance(red: f64, green: f64, blue: f64) -> f64 {
        let linear = |value: f64| {
            if value <= 0.04045 {
                value / 12.92
            } else {
                ((value + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * linear(red) + 0.7152 * linear(green) + 0.0722 * linear(blue)
    }

    fn contrast(first: f64, second: f64) -> f64 {
        (first.max(second) + 0.05) / (first.min(second) + 0.05)
    }

    fn text_luminance(widget: &impl IsA<gtk4::Widget>) -> f64 {
        let color = widget.as_ref().style_context().color();
        luminance(
            f64::from(color.red()),
            f64::from(color.green()),
            f64::from(color.blue()),
        )
    }

    /// Luminance of what is painted under `widget`'s text: the most common colour of the
    /// rendered widget (text pixels are a minority), composited over the toast ink.
    fn painted_luminance(
        window: &gtk4::Window,
        widget: &impl IsA<gtk4::Widget>,
    ) -> Result<f64, Box<dyn std::error::Error>> {
        let widget = widget.as_ref();
        let (width, height) = (widget.width(), widget.height());
        assert!(
            width > 0 && height > 0,
            "{} is not laid out",
            widget.css_name()
        );
        let paintable = gtk4::WidgetPaintable::new(Some(widget));
        let snapshot = gtk4::Snapshot::new();
        paintable.snapshot(&snapshot, f64::from(width), f64::from(height));
        let node = snapshot.to_node().ok_or("nothing rendered")?;
        let surface = window.surface().ok_or("window not realized")?;
        let renderer = gtk4::gsk::Renderer::for_surface(&surface).ok_or("no renderer")?;
        let texture = renderer.render_texture(&node, None);
        renderer.unrealize();
        let (tex_width, tex_height) = (
            usize::try_from(texture.width())?,
            usize::try_from(texture.height())?,
        );
        let stride = tex_width * 4;
        let mut pixels = vec![0u8; stride * tex_height];
        texture.download(&mut pixels, stride);
        // Toast ink (#1F2526) shows through translucent backgrounds.
        let ink = [31.0, 37.0, 38.0];
        let mut counts = std::collections::HashMap::<[u8; 3], usize>::new();
        for pixel in pixels.as_chunks::<4>().0 {
            // Downloaded as premultiplied BGRA (cairo ARGB32, little endian).
            let alpha = f64::from(pixel[3]) / 255.0;
            let channel = |value: u8, base: f64| -> u8 {
                let composited = f64::from(value) + base * (1.0 - alpha);
                composited.round().clamp(0.0, 255.0) as u8
            };
            let rgb = [
                channel(pixel[2], ink[0]),
                channel(pixel[1], ink[1]),
                channel(pixel[0], ink[2]),
            ];
            *counts.entry(rgb).or_default() += 1;
        }
        let ([red, green, blue], _) = counts
            .into_iter()
            .max_by_key(|(_, count)| *count)
            .ok_or("empty render")?;
        Ok(luminance(
            f64::from(red) / 255.0,
            f64::from(green) / 255.0,
            f64::from(blue) / 255.0,
        ))
    }

    fn descendants(widget: &gtk4::Widget, found: &mut Vec<gtk4::Widget>) {
        found.push(widget.clone());
        let mut child = widget.first_child();
        while let Some(current) = child {
            descendants(&current, found);
            child = current.next_sibling();
        }
    }

    /// Every toast goes through this module, so none escapes the shared look or plain text.
    #[test]
    fn toasts_are_only_built_here() -> Result<(), Box<dyn std::error::Error>> {
        fn visit(
            dir: &std::path::Path,
            offenders: &mut Vec<String>,
        ) -> Result<(), Box<dyn std::error::Error>> {
            for entry in std::fs::read_dir(dir)? {
                let path = entry?.path();
                if path.is_dir() {
                    visit(&path, offenders)?;
                } else if path
                    .extension()
                    .is_some_and(|ext| ext == "rs" || ext == "inc")
                    && !path.ends_with("ui/toast.rs")
                {
                    let source = std::fs::read_to_string(&path)?;
                    if source.contains("Toast::new(") || source.contains("Toast::builder(") {
                        offenders.push(path.display().to_string());
                    }
                }
            }
            Ok(())
        }
        let mut offenders = Vec::new();
        visit(
            &std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src"),
            &mut offenders,
        )?;
        assert!(
            offenders.is_empty(),
            "build toasts with crate::ui::toast: {offenders:?}"
        );
        Ok(())
    }

    /// Run by `native_gtk_smoke`: a toast with an action, as shown after deleting a secret,
    /// renders readable text on what is actually painted behind it (WCAG AA, 4.5:1). Both the
    /// message (ink on ink) and the action button (white on white) used to fail.
    pub(crate) fn native_toast_scenario() -> Result<(), Box<dyn std::error::Error>> {
        let display = gtk4::gdk::Display::default().ok_or("no graphical display")?;
        crate::ui::theme::install(&display);
        let overlay = adw::ToastOverlay::new();
        overlay.set_child(Some(&gtk4::Box::new(gtk4::Orientation::Vertical, 0)));
        let window = gtk4::Window::builder()
            .default_width(720)
            .default_height(320)
            .child(&overlay)
            .build();
        window.present();

        // Same wiring as the main window, where `win.show-trash` exists: without the action
        // GTK greys the button out, which is not what users see.
        let actions = gtk4::gio::SimpleActionGroup::new();
        actions.add_action(&gtk4::gio::SimpleAction::new("show-trash", None));
        overlay.insert_action_group("win", Some(&actions));

        // User data must stay plain text: this title is invalid Pango markup.
        let message = "\"R&D <prod>\" was moved to trash.";
        let toast = super::with_action(message, "Show trash", "win.show-trash");
        assert!(!toast.uses_markup());
        overlay.add_toast(toast);
        crate::ui::theme_tests::settle();

        let mut widgets = Vec::new();
        descendants(overlay.upcast_ref(), &mut widgets);
        let toast_widget = widgets
            .iter()
            .find(|widget| widget.css_name() == "toast")
            .ok_or("toast not shown")?;
        let title = widgets
            .iter()
            .filter_map(|widget| widget.clone().downcast::<gtk4::Label>().ok())
            .find(|label| label.text() == message)
            .ok_or("message not shown as plain text")?;
        let action = widgets
            .iter()
            .filter_map(|widget| widget.clone().downcast::<gtk4::Button>().ok())
            .find(|button| button.label().as_deref() == Some("Show trash"))
            .ok_or("action button not shown")?;
        assert!(action.is_sensitive(), "the action resolves");
        let action_label = action
            .child()
            .and_downcast::<gtk4::Label>()
            .ok_or("action button has no label")?;

        let ink = painted_luminance(&window, toast_widget)?;
        let message_contrast = contrast(text_luminance(&title), ink);
        assert!(
            message_contrast >= 4.5,
            "toast message contrast {message_contrast:.2} is below 4.5:1"
        );
        for state in [
            gtk4::StateFlags::NORMAL,
            gtk4::StateFlags::PRELIGHT,
            gtk4::StateFlags::ACTIVE,
        ] {
            action.set_state_flags(state, false);
            crate::ui::theme_tests::settle();
            let behind = painted_luminance(&window, &action)?;
            let action_contrast = contrast(text_luminance(&action_label), behind);
            assert!(
                action_contrast >= 4.5,
                "toast action contrast {action_contrast:.2} is below 4.5:1 ({state:?})"
            );
            action.unset_state_flags(state);
        }
        window.destroy();
        Ok(())
    }
}
