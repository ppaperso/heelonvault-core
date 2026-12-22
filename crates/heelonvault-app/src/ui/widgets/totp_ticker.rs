//! Live TOTP countdown: a ring that burns down with the code period, the seconds left in
//! its centre, and the code itself, masked until revealed.
//!
//! The ring needs no secret: TOTP steps are aligned on Unix time, so the period alone gives
//! the countdown. A revealed code is shown until its step ends, then masked again; in live
//! mode (the editor, which holds the parsed key) every new code is shown as it comes. From
//! [`EXPIRING_SECONDS`] left, the ticker turns red and the code pulses.

use std::cell::{Cell, RefCell};
use std::f64::consts::PI;
use std::rc::Rc;
use std::time::{SystemTime, UNIX_EPOCH};

use gtk4::glib;
use gtk4::prelude::*;
use gtk4::{Align, Orientation};
use heelonvault_core::i18n::{I18nArg, tr_args};
use heelonvault_core::services::totp_entry::{TotpCode, TotpDisplay};
use zeroize::Zeroizing;

/// Seconds left from which the code is about to expire: red ring, red pulsing code.
pub const EXPIRING_SECONDS: u64 = 9;
const RING_SIZE: i32 = 28;
const RING_WIDTH: f64 = 3.0;
const TRACK_RGBA: (f64, f64, f64, f64) = (0.027, 0.224, 0.227, 0.14);
/// `@hv_brand_800`.
const CALM_RGB: (f64, f64, f64) = (0.039, 0.373, 0.361);
/// `@hv_danger_strong`.
const EXPIRING_RGB: (f64, f64, f64) = (0.643, 0.149, 0.145);
const EXPIRING_CLASS: &str = "totp-expiring";
const REVEALED_CLASS: &str = "totp-revealed";

/// Provides the code of a Unix time in live mode.
type LiveSource = Box<dyn Fn(u64) -> Option<TotpCode>>;
type ActivateHandler = Box<dyn Fn(&TotpTicker, bool)>;

/// "123 456" for six digits, "1234 5678" for eight: easier to read and retype.
pub(crate) fn group_code(code: &str) -> Zeroizing<String> {
    let split = code.chars().count() / 2;
    let mut grouped = Zeroizing::new(String::with_capacity(code.len() + 1));
    for (index, digit) in code.chars().enumerate() {
        if index == split && split > 0 {
            grouped.push(' ');
        }
        grouped.push(digit);
    }
    grouped
}

fn masked(digits: u8) -> String {
    group_code(&"•".repeat(usize::from(digits))).to_string()
}

/// Position in the current period: (seconds left rounded up, fraction left, step).
fn position(now_millis: u128, period: u64) -> (u64, f64, u64) {
    let period_millis = u128::from(period.max(1)) * 1000;
    let left_millis = period_millis - now_millis % period_millis;
    let seconds_left = u64::try_from(left_millis.div_ceil(1000)).unwrap_or(period);
    let step = u64::try_from(now_millis / period_millis).unwrap_or(0);
    // Both values are below 2^53 here: exact as f64.
    let fraction = left_millis as f64 / period_millis as f64;
    (seconds_left, fraction, step)
}

fn now_millis() -> u128 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_millis())
}

struct State {
    period: Cell<u64>,
    digits: Cell<u8>,
    /// Step of the code on display; `None` while masked.
    shown_step: Cell<Option<u64>>,
    shown_seconds: Cell<Option<u64>>,
    expiring: Cell<bool>,
    fraction: Cell<f64>,
    live: RefCell<Option<LiveSource>>,
    on_activate: RefCell<Option<ActivateHandler>>,
}

/// Cloning shares the same widget (GTK handles are refcounted).
#[derive(Clone)]
pub struct TotpTicker {
    root: gtk4::Box,
    ring: gtk4::DrawingArea,
    seconds_label: gtk4::Label,
    code_button: gtk4::Button,
    code_label: gtk4::Label,
    state: Rc<State>,
}

impl TotpTicker {
    pub fn new(display: TotpDisplay) -> Self {
        let ring = gtk4::DrawingArea::builder()
            .content_width(RING_SIZE)
            .content_height(RING_SIZE)
            .build();
        let seconds_label = gtk4::Label::new(None);
        seconds_label.add_css_class("totp-ticker-seconds");
        seconds_label.set_halign(Align::Center);
        seconds_label.set_valign(Align::Center);
        let ring_overlay = gtk4::Overlay::new();
        ring_overlay.set_child(Some(&ring));
        ring_overlay.add_overlay(&seconds_label);
        ring_overlay.set_valign(Align::Center);
        ring_overlay.add_css_class("totp-ticker-ring");

        let code_label = gtk4::Label::new(Some(&masked(display.digits)));
        code_label.add_css_class("totp-ticker-code");
        code_label.set_single_line_mode(true);
        let code_button = gtk4::Button::builder().child(&code_label).build();
        code_button.add_css_class("flat");
        code_button.add_css_class("totp-ticker-button");
        code_button.set_valign(Align::Center);

        let root = gtk4::Box::builder()
            .orientation(Orientation::Horizontal)
            .spacing(6)
            .valign(Align::Center)
            .build();
        root.add_css_class("totp-ticker");
        root.append(&ring_overlay);
        root.append(&code_button);

        let ticker = Self {
            root,
            ring,
            seconds_label,
            code_button,
            code_label,
            state: Rc::new(State {
                period: Cell::new(display.period),
                digits: Cell::new(display.digits),
                shown_step: Cell::new(None),
                shown_seconds: Cell::new(None),
                expiring: Cell::new(false),
                fraction: Cell::new(1.0),
                live: RefCell::new(None),
                on_activate: RefCell::new(None),
            }),
        };

        let state = Rc::downgrade(&ticker.state);
        ticker.ring.set_draw_func(move |_, cr, width, height| {
            if let Some(state) = state.upgrade() {
                draw_ring(
                    cr,
                    width,
                    height,
                    state.fraction.get(),
                    state.expiring.get(),
                );
            }
        });
        {
            let weak = ticker.downgrade();
            ticker.code_button.connect_clicked(move |_| {
                if let Some(ticker) = weak.upgrade() {
                    let revealed = ticker.is_revealed();
                    if let Some(handler) = ticker.state.on_activate.borrow().as_ref() {
                        handler(&ticker, revealed);
                    }
                }
            });
        }
        {
            // Frame by frame while mapped (GTK pauses ticks for unmapped widgets); weak
            // references, the ring owns this callback.
            let weak = ticker.downgrade();
            ticker
                .ring
                .add_tick_callback(move |_, _| match weak.upgrade() {
                    Some(ticker) => {
                        ticker.tick(now_millis());
                        glib::ControlFlow::Continue
                    }
                    None => glib::ControlFlow::Break,
                });
        }
        ticker.tick(now_millis());
        ticker.refresh_i18n();
        ticker
    }

    fn downgrade(&self) -> WeakTicker {
        WeakTicker {
            root: self.root.downgrade(),
            ring: self.ring.downgrade(),
            seconds_label: self.seconds_label.downgrade(),
            code_button: self.code_button.downgrade(),
            code_label: self.code_label.downgrade(),
            state: Rc::downgrade(&self.state),
        }
    }

    pub fn widget(&self) -> &gtk4::Box {
        &self.root
    }

    /// Runs `handler(ticker, revealed)` when the code is clicked.
    pub fn connect_activate(&self, handler: impl Fn(&TotpTicker, bool) + 'static) {
        *self.state.on_activate.borrow_mut() = Some(Box::new(handler));
    }

    pub fn is_revealed(&self) -> bool {
        self.state.shown_step.get().is_some()
    }

    /// Shows `code` until its step ends.
    pub fn reveal(&self, code: &TotpCode) {
        self.state.period.set(code.period());
        self.code_label.set_text(&group_code(code.code()));
        self.state.shown_step.set(Some(code.step()));
        self.code_label.add_css_class(REVEALED_CLASS);
        self.state.shown_seconds.set(None);
        // The next frame updates the countdown.
        self.refresh_tooltips();
    }

    /// Hides the code.
    pub fn mask(&self) {
        self.state.shown_step.set(None);
        self.code_label.remove_css_class(REVEALED_CLASS);
        self.code_label.set_text(&masked(self.state.digits.get()));
        self.state.shown_seconds.set(None);
        self.refresh_tooltips();
    }

    /// Live mode (`Some`): shows the code `source` gives for every step, never masks.
    pub fn set_live(&self, display: TotpDisplay, source: Option<LiveSource>) {
        self.state.period.set(display.period);
        self.state.digits.set(display.digits);
        let live = source.is_some();
        *self.state.live.borrow_mut() = source;
        self.code_button.set_can_target(!live);
        self.mask();
        self.tick(now_millis());
    }

    pub fn refresh_i18n(&self) {
        self.state.shown_seconds.set(None);
        self.refresh_tooltips();
    }

    fn refresh_tooltips(&self) {
        let seconds = self.state.shown_seconds.get().unwrap_or(0);
        self.root.set_tooltip_text(Some(&tr_args(
            "totp-ticker-tooltip",
            &[(
                "seconds",
                I18nArg::Num(i64::try_from(seconds).unwrap_or(i64::MAX)),
            )],
        )));
        let tooltip = if self.state.live.borrow().is_some() {
            None
        } else if self.is_revealed() {
            Some(heelonvault_core::tr!("totp-ticker-copy-tooltip"))
        } else {
            Some(heelonvault_core::tr!("totp-ticker-reveal-tooltip"))
        };
        self.code_button.set_tooltip_text(tooltip.as_deref());
    }

    fn tick(&self, now_millis: u128) {
        let (seconds_left, fraction, step) = position(now_millis, self.state.period.get());
        self.state.fraction.set(fraction);

        if let Some(source) = self.state.live.borrow().as_ref() {
            if self.state.shown_step.get() != Some(step) {
                let unix = u64::try_from(now_millis / 1000).unwrap_or(0);
                if let Some(code) = source(unix) {
                    self.code_label.set_text(&group_code(code.code()));
                    self.code_label.add_css_class(REVEALED_CLASS);
                    self.state.shown_step.set(Some(code.step()));
                }
            }
        } else if self
            .state
            .shown_step
            .get()
            .is_some_and(|shown| shown != step)
        {
            self.mask();
        }

        let expiring = seconds_left <= EXPIRING_SECONDS;
        if self.state.expiring.replace(expiring) != expiring {
            if expiring {
                self.root.add_css_class(EXPIRING_CLASS);
            } else {
                self.root.remove_css_class(EXPIRING_CLASS);
            }
        }
        if self.state.shown_seconds.get() != Some(seconds_left) {
            self.state.shown_seconds.set(Some(seconds_left));
            self.seconds_label.set_text(&seconds_left.to_string());
            self.refresh_tooltips();
        }
        self.ring.queue_draw();
    }
}

struct WeakTicker {
    root: glib::WeakRef<gtk4::Box>,
    ring: glib::WeakRef<gtk4::DrawingArea>,
    seconds_label: glib::WeakRef<gtk4::Label>,
    code_button: glib::WeakRef<gtk4::Button>,
    code_label: glib::WeakRef<gtk4::Label>,
    state: std::rc::Weak<State>,
}

impl WeakTicker {
    fn upgrade(&self) -> Option<TotpTicker> {
        Some(TotpTicker {
            root: self.root.upgrade()?,
            ring: self.ring.upgrade()?,
            seconds_label: self.seconds_label.upgrade()?,
            code_button: self.code_button.upgrade()?,
            code_label: self.code_label.upgrade()?,
            state: self.state.upgrade()?,
        })
    }
}

fn draw_ring(cr: &gtk4::cairo::Context, width: i32, height: i32, fraction: f64, expiring: bool) {
    let size = f64::from(width.min(height));
    let (center_x, center_y) = (f64::from(width) / 2.0, f64::from(height) / 2.0);
    let radius = (size - RING_WIDTH) / 2.0;
    if radius <= 0.0 {
        return;
    }
    cr.set_line_width(RING_WIDTH);
    cr.set_line_cap(gtk4::cairo::LineCap::Round);
    let (red, green, blue, alpha) = TRACK_RGBA;
    cr.set_source_rgba(red, green, blue, alpha);
    cr.arc(center_x, center_y, radius, 0.0, 2.0 * PI);
    if cr.stroke().is_err() || fraction <= 0.0 {
        return;
    }
    let (red, green, blue) = if expiring { EXPIRING_RGB } else { CALM_RGB };
    cr.set_source_rgb(red, green, blue);
    // Starts at 12 o'clock and burns down clockwise.
    let start = -PI / 2.0;
    cr.arc(
        center_x,
        center_y,
        radius,
        start,
        start + 2.0 * PI * fraction,
    );
    let _ = cr.stroke();
}

/// Native GTK check of the ticker (run from `native_gtk_smoke`).
#[cfg(test)]
pub(crate) fn native_totp_ticker_scenario() -> Result<(), Box<dyn std::error::Error>> {
    use heelonvault_core::services::totp_entry::TotpConfig;

    const KEY: &str = "GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ";
    let display = TotpDisplay {
        period: 30,
        digits: 6,
    };
    let ticker = TotpTicker::new(display);
    assert_eq!(ticker.code_label.text().as_str(), "••• •••");
    let activations = Rc::new(Cell::new(0));
    let sink = Rc::clone(&activations);
    ticker.connect_activate(move |_, _| sink.set(sink.get() + 1));
    ticker.code_button.emit_clicked();
    assert_eq!(activations.get(), 1);

    // Revealed at 20 s left (calm), red at 9 s, masked when the step ends.
    let config = TotpConfig::parse(KEY)?;
    let code = config.code_at(1_000_000_000 * 30 + 10);
    let base = u128::from(code.step()) * 30_000;
    ticker.reveal(&code);
    ticker.tick(base + 10_000);
    assert!(ticker.is_revealed());
    assert_eq!(
        ticker.code_label.text().replace(' ', ""),
        code.code(),
        "the revealed code is shown"
    );
    assert!(!ticker.root.has_css_class(EXPIRING_CLASS));
    assert_eq!(ticker.seconds_label.text().as_str(), "20");
    ticker.tick(base + 21_000);
    assert!(ticker.root.has_css_class(EXPIRING_CLASS));
    assert_eq!(ticker.seconds_label.text().as_str(), "9");
    ticker.tick(base + 30_000);
    assert!(!ticker.is_revealed());
    assert!(!ticker.root.has_css_class(EXPIRING_CLASS));
    assert_eq!(ticker.code_label.text().as_str(), "••• •••");

    // Live mode follows every new code.
    let live = Rc::new(TotpConfig::parse(KEY)?);
    let source = Rc::clone(&live);
    ticker.set_live(
        display,
        Some(Box::new(move |unix| Some(source.code_at(unix)))),
    );
    ticker.tick(base + 1_000);
    let first = ticker.code_label.text().to_string();
    ticker.tick(base + 31_000);
    assert!(ticker.is_revealed());
    assert_ne!(ticker.code_label.text().as_str(), first);
    assert_eq!(
        ticker.code_label.text().replace(' ', ""),
        live.code_at(u64::try_from((base + 31_000) / 1000)?).code()
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn position_counts_down_within_the_period() {
        assert_eq!(position(0, 30).0, 30);
        assert_eq!(position(29_001, 30).0, 1);
        assert_eq!(position(21_000, 30).0, 9);
        assert_eq!(position(30_000, 30), (30, 1.0, 1));
        assert!((position(15_000, 30).1 - 0.5).abs() < f64::EPSILON);
    }

    #[test]
    fn codes_are_grouped_and_masked() {
        assert_eq!(group_code("123456").as_str(), "123 456");
        assert_eq!(group_code("12345678").as_str(), "1234 5678");
        assert_eq!(masked(6), "••• •••");
        assert_eq!(masked(8), "•••• ••••");
    }
}
