//! "New secret": the primary action of the secret list.
//!
//! One window action (`win.new-secret`, `Ctrl+N`) backs two buttons: a pill at the top right
//! of the secrets panel, next to the search, and a larger one in the empty state of an empty vault,
//! which is where creating matters most. Both follow the action's enabled state, so a shared
//! vault the user cannot write to greys them out (with an explanation) instead of refusing
//! after the click. The click handler still re-checks access on its own.

use gtk4::prelude::*;
use std::cell::Cell;
use std::rc::Rc;

pub(super) const ACTION: &str = "new-secret";
pub(super) const ACCEL: &str = "<Primary>n";

/// Whether the active list lets the user create a secret.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum CreateAccess {
    /// Own vault, admin of a shared vault, or no single vault (cross-vault search, nothing
    /// selected): the handler picks or checks the vault.
    Allowed,
    /// Shared vault without the admin role.
    ReadOnly,
    /// Session locked: nothing can be created until the next sign-in.
    Locked,
}

impl CreateAccess {
    /// Creation rule of the click handler: own vault, or admin of the shared one.
    pub(super) fn of_vault(is_shared: bool, can_admin: bool) -> Self {
        if !is_shared || can_admin {
            Self::Allowed
        } else {
            Self::ReadOnly
        }
    }
}

/// The two "New secret" buttons and the action they share.
#[derive(Clone)]
pub(super) struct CreateSecret {
    pub(super) action: gtk4::gio::SimpleAction,
    pub(super) toolbar_button: gtk4::Button,
    toolbar_label: gtk4::Label,
    pub(super) empty_button: gtk4::Button,
    empty_label: gtk4::Label,
    access: Rc<Cell<CreateAccess>>,
    /// The empty state currently describes an empty vault (not loading, locked, failed…).
    empty_vault: Rc<Cell<bool>>,
}

fn button_content(label_key: &str, css_class: &str) -> (gtk4::Button, gtk4::Label) {
    let content = gtk4::Box::builder()
        .orientation(gtk4::Orientation::Horizontal)
        .spacing(6)
        .halign(gtk4::Align::Center)
        .build();
    let icon = gtk4::Image::from_icon_name("hv-add-symbolic");
    icon.set_pixel_size(16);
    let label = gtk4::Label::new(Some(heelonvault_core::tr!(label_key).as_str()));
    content.append(&icon);
    content.append(&label);
    let button = gtk4::Button::builder()
        .child(&content)
        .valign(gtk4::Align::Center)
        .action_name(format!("win.{ACTION}"))
        .build();
    button.add_css_class("suggested-action");
    button.add_css_class("pill");
    button.add_css_class(css_class);
    (button, label)
}

impl CreateSecret {
    /// Build the buttons and the (not yet registered) action, disabled until a list loads.
    pub(super) fn new() -> Self {
        let action = gtk4::gio::SimpleAction::new(ACTION, None);
        let (toolbar_button, toolbar_label) =
            button_content("main-new-secret", "main-create-secret-button");
        let (empty_button, empty_label) =
            button_content("main-empty-create", "main-empty-create-button");
        empty_button.set_halign(gtk4::Align::Center);
        empty_button.set_margin_top(8);
        let create = Self {
            action,
            toolbar_button,
            toolbar_label,
            empty_button,
            empty_label,
            access: Rc::new(Cell::new(CreateAccess::Locked)),
            empty_vault: Rc::new(Cell::new(false)),
        };
        create.apply();
        create
    }

    pub(super) fn access(&self) -> CreateAccess {
        self.access.get()
    }

    pub(super) fn set_access(&self, access: CreateAccess) {
        self.access.set(access);
        self.apply();
    }

    /// Offer the large button only while the empty state shows an empty vault.
    pub(super) fn set_empty_vault(&self, empty_vault: bool) {
        self.empty_vault.set(empty_vault);
        self.apply();
    }

    pub(super) fn refresh_i18n(&self) {
        self.toolbar_label
            .set_text(heelonvault_core::tr!("main-new-secret").as_str());
        self.empty_label
            .set_text(heelonvault_core::tr!("main-empty-create").as_str());
        self.apply();
    }

    fn apply(&self) {
        let access = self.access.get();
        self.action.set_enabled(access == CreateAccess::Allowed);
        let tooltip = match access {
            CreateAccess::Allowed => heelonvault_core::tr!("main-new-secret-tooltip"),
            CreateAccess::ReadOnly => heelonvault_core::tr!("main-new-secret-read-only"),
            CreateAccess::Locked => heelonvault_core::tr!("main-session-locked-title"),
        };
        self.toolbar_button.set_tooltip_text(Some(tooltip.as_str()));
        self.empty_button.set_tooltip_text(Some(tooltip.as_str()));
        // A read-only vault keeps its explanation in the empty state's text instead.
        self.empty_button
            .set_visible(self.empty_vault.get() && access == CreateAccess::Allowed);
    }
}

#[cfg(test)]
mod tests {
    use super::CreateAccess;

    #[test]
    fn creation_follows_the_handler_rule() {
        assert_eq!(CreateAccess::of_vault(false, false), CreateAccess::Allowed);
        assert_eq!(CreateAccess::of_vault(true, true), CreateAccess::Allowed);
        assert_eq!(CreateAccess::of_vault(true, false), CreateAccess::ReadOnly);
    }
}
