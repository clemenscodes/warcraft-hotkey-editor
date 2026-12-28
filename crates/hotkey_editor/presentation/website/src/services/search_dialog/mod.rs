use dioxus::prelude::Callback;

pub mod context;

#[derive(Clone, Copy, PartialEq)]
pub struct SearchDialogDismiss {
    open_change_handler: Callback<bool>,
}

impl From<Callback<bool>> for SearchDialogDismiss {
    fn from(open_change_handler: Callback<bool>) -> Self {
        Self {
            open_change_handler,
        }
    }
}

impl SearchDialogDismiss {
    pub fn dismiss(&self) {
        self.open_change_handler.call(false);
    }
}
