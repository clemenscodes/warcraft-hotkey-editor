pub mod persistence;

use crate::custom_keys::persistence::CustomKeysPersistence;
use dioxus::prelude::{ReadableExt, Signal, WritableExt};
use domain_driven_design_application::adapter::Adapter;
use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
use domain_driven_design_application::port::{DrivenPort, Port};
use hotkey_editor_application::custom_keys::KeysText;
use hotkey_editor_application::custom_keys::repository::KeysRepository;
use std::convert::Infallible;

#[derive(Clone, Copy)]
pub struct CustomKeysRepository {
    keys_text: Signal<KeysText>,
}

impl From<Signal<KeysText>> for CustomKeysRepository {
    fn from(keys_text: Signal<KeysText>) -> Self {
        Self { keys_text }
    }
}

impl Layer for CustomKeysRepository {
    type Layer = InfrastructureLayer;
}

impl Adapter for CustomKeysRepository {}

impl Port for CustomKeysRepository {}

impl DrivenPort for CustomKeysRepository {}

impl KeysRepository for CustomKeysRepository {
    type RepositoryError = Infallible;

    fn try_read_text(&self) -> Result<KeysText, Infallible> {
        Ok(self.keys_text.peek().clone())
    }

    fn try_save_text(&self, keys_text: KeysText) -> Result<(), Infallible> {
        CustomKeysPersistence::save(keys_text.text());
        let mut keys_signal = self.keys_text;
        keys_signal.set(keys_text);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use dioxus::prelude::{ScopeId, VNode, VirtualDom};
    use wasm_bindgen_test::{wasm_bindgen_test, wasm_bindgen_test_configure};

    wasm_bindgen_test_configure!(run_in_browser);

    fn application_factory() -> VirtualDom {
        VirtualDom::new(VNode::empty)
    }

    #[wasm_bindgen_test]
    fn a_saved_text_reaches_the_signal_and_the_storage() {
        application_factory().in_scope(ScopeId::ROOT, || {
            CustomKeysPersistence::remove();
            let keys_text = Signal::new(KeysText::default());
            let repository = CustomKeysRepository::from(keys_text);
            let default_text = repository.try_read_text();

            let outcome = repository.try_save_text(KeysText::from("[Ctr1]"));

            assert_eq!(default_text, Ok(KeysText::default()));
            assert_eq!(outcome, Ok(()));
            assert_eq!(repository.try_read_text(), Ok(KeysText::from("[Ctr1]")));
            assert_eq!(CustomKeysPersistence::load().as_deref(), Some("[Ctr1]"));
        });
    }
}
