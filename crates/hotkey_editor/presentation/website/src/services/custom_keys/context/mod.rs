use dioxus::prelude::{Signal, use_context};
use keybind_core_custom_keys::CustomKeys;

use crate::services::custom_keys::service::CustomKeysService;

pub(crate) fn use_loaded_keys() -> Signal<CustomKeys> {
    use_context()
}

pub(crate) fn use_custom_keys_service() -> CustomKeysService {
    use_context()
}
