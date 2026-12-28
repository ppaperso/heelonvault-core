use gtk4::{Button, Entry, Label};

/// Structure contenant tous les widgets de la dialogue de configuration du PIN.
#[derive(Clone)]
pub struct PinSetupDialogWidgets {
    pub window: gtk4::Window,
    pub pin_entry: Entry,
    pub confirm_entry: Entry,
    pub feedback_label: Label,
    pub save_button: Button,
    pub disable_button: Option<Button>,
}
