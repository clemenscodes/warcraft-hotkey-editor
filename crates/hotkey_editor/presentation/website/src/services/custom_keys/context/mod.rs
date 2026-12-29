use dioxus::prelude::{Signal, use_context};
use hotkey_editor_application::custom_keys::KeysText;

use crate::services::custom_keys::service::CustomKeysService;

pub(crate) fn use_loaded_keys() -> Signal<KeysText> {
    use_context()
}

pub(crate) fn use_custom_keys_service() -> CustomKeysService {
    use_context()
}
