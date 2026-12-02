use std::rc::Rc;

use gtk4::prelude::*;
use gtk4::{Align, Orientation};

use crate::ui::license_badge::LicenseDisplay;

/// Header license pill: "Free" or "Premium", with the license facts in its tooltip.
pub(super) struct HeaderLicenseBadge {
    pub widget: gtk4::Widget,
    /// Re-applies the label and tooltip translations on a language change.
    pub refresh: Rc<dyn Fn()>,
    /// The Premium pill is a button that opens the license diagnostics; `None` for Free.
    pub premium_button: Option<gtk4::Button>,
}

pub(super) fn build_header_license_badge(license: &LicenseDisplay) -> HeaderLicenseBadge {
    let pill = gtk4::Box::builder()
        .orientation(Orientation::Horizontal)
        .spacing(6)
        .valign(Align::Center)
        .build();
    pill.add_css_class("license-pill");

    if license.is_premium() {
        pill.add_css_class("license-pill-premium");
        let shield = gtk4::Image::from_icon_name("hv-shield-ok-symbolic");
        shield.add_css_class("license-pill-icon");
        pill.append(&shield);
    } else {
        pill.add_css_class("license-pill-free");
        let dot = gtk4::Box::builder().valign(Align::Center).build();
        dot.add_css_class("license-pill-dot");
        pill.append(&dot);
    }

    let label = gtk4::Label::new(Some(license.pill_label().as_str()));
    label.add_css_class("license-pill-label");
    pill.append(&label);

    let (widget, premium_button) = if license.is_premium() {
        let button = gtk4::Button::builder()
            .child(&pill)
            .valign(Align::Center)
            .build();
        button.add_css_class("flat");
        button.add_css_class("license-pill-button");
        (button.clone().upcast::<gtk4::Widget>(), Some(button))
    } else {
        (pill.upcast::<gtk4::Widget>(), None)
    };
    widget.set_tooltip_text(Some(license.tooltip_text().as_str()));

    let license = license.clone();
    let widget_for_refresh = widget.clone();
    let refresh: Rc<dyn Fn()> = Rc::new(move || {
        label.set_text(license.pill_label().as_str());
        widget_for_refresh.set_tooltip_text(Some(license.tooltip_text().as_str()));
    });

    HeaderLicenseBadge {
        widget,
        refresh,
        premium_button,
    }
}
