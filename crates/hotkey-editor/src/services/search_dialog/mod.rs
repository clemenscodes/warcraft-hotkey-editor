use dioxus::prelude::Callback;

pub mod context;

#[derive(Clone, Copy, PartialEq)]
pub struct SearchDialogDismiss {
    on_open_change: Callback<bool>,
}

impl From<Callback<bool>> for SearchDialogDismiss {
    fn from(on_open_change: Callback<bool>) -> Self {
        Self { on_open_change }
    }
}

impl SearchDialogDismiss {
    pub fn dismiss(&self) {
        self.on_open_change.call(false);
    }
}
