use gtk4::{Button, Entry, Label, Window};

/// Structure contenant tous les widgets de la dialogue de debitage par PIN.
#[derive(Clone)]
pub struct PinUnlockDialogWidgets {
    pub window: Window,
    pub pin_entry: Entry,
    pub feedback_label: Label,
    pub unlock_button: Button,
    pub fallback_button: Button,
    pub quit_button: Button,
}
