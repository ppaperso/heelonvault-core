//! Opening web pages in the user's default browser.

/// Opens `uri` in the default browser, attached to `parent` when there is one.
///
/// Goes through `gtk4::show_uri`, which hands the link to the platform launcher
/// (ShellExecute on Windows, the desktop portal or GIO on Linux). Do not call
/// `gio::AppInfo::launch_default_for_uri` for web links: on Windows it resolves
/// the `https` handler through GLib's own lookup, which can fail and left the
/// upgrade links without any effect (`tests/external_links.rs` guards this).
pub fn open_in_browser(parent: Option<&gtk4::Window>, uri: &str) {
    gtk4::show_uri(parent, uri, gtk4::gdk::CURRENT_TIME);
}
