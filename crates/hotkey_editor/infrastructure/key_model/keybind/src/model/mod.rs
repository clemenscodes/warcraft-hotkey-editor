use domain_driven_design_application::adapter::Adapter;
use domain_driven_design_application::anti_corruption_layer::AntiCorruptionLayer;
use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
use domain_driven_design_application::port::{DrivenPort, Port};
use hotkey_editor_application::custom_keys::KeysText;
use keybind_application::custom_keys::CustomKeys;
use keybind_application::game::reference::GameReference;
use keybind_application::template::Templates;
use std::cell::RefCell;
use std::rc::Rc;

#[derive(Clone)]
pub struct KeyModel {
    pub(crate) game_reference: GameReference,
    pub(crate) templates: Rc<Templates>,
    present_keys: Rc<RefCell<Option<PresentKeys>>>,
}

#[derive(Clone)]
struct PresentKeys {
    keys_text: KeysText,
    custom_keys: CustomKeys,
}

impl Layer for KeyModel {
    type Layer = InfrastructureLayer;
}

impl Adapter for KeyModel {}

impl AntiCorruptionLayer for KeyModel {}

impl Port for KeyModel {}

impl DrivenPort for KeyModel {}

impl From<(GameReference, Templates)> for KeyModel {
    fn from((game_reference, templates): (GameReference, Templates)) -> Self {
        Self {
            game_reference,
            templates: Rc::new(templates),
            present_keys: Rc::default(),
        }
    }
}

impl KeyModel {
    pub(crate) fn resolve_keys(&self, keys_text: &KeysText) -> CustomKeys {
        match self.maybe_present_keys(keys_text) {
            Some(custom_keys) => custom_keys,
            None => {
                let custom_keys = self.game_reference.parse_keys(keys_text.text());
                self.save_keys(keys_text.clone(), custom_keys.clone());
                custom_keys
            }
        }
    }

    pub(crate) fn resolve_normal_form(&self, keys_text: &KeysText) -> KeysText {
        match self.maybe_present_keys(keys_text) {
            Some(custom_keys) => {
                let custom_keys = self.game_reference.normalize_keys(custom_keys);
                KeysText::from(custom_keys.to_string())
            }
            None => self.resolve_text(self.game_reference.parse_keys(keys_text.text())),
        }
    }

    pub(crate) fn resolve_text(&self, custom_keys: CustomKeys) -> KeysText {
        let keys_text = KeysText::from(custom_keys.to_string());
        self.save_keys(keys_text.clone(), custom_keys);
        keys_text
    }

    fn maybe_present_keys(&self, keys_text: &KeysText) -> Option<CustomKeys> {
        let present_keys = self.present_keys.borrow();
        let present_keys = present_keys.as_ref();
        let present_keys = present_keys.filter(|present_keys| present_keys.keys_text == *keys_text);
        present_keys.map(|present_keys| present_keys.custom_keys.clone())
    }

    fn save_keys(&self, keys_text: KeysText, custom_keys: CustomKeys) {
        self.present_keys.replace(Some(PresentKeys {
            keys_text,
            custom_keys,
        }));
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    pub(crate) mod fixture {
        use super::*;
        use domain_driven_design_application::query::Query;
        use hotkey_editor_application::custom_keys::command::KeysCommand;
        use hotkey_editor_application::custom_keys::model::{KeyChangeModel, KeyQueryModel};
        use hotkey_editor_application::hotkey::AbilityIdentity;
        use hotkey_editor_application::identity::ObjectIdentity;
        use hotkey_editor_application::slot::SlotIdentity;
        use keybind_application::catalog::Catalog;
        use keybind_application::game::source::GameSource as _;
        use keybind_application::template::catalog::TemplateCatalog as _;
        use keybind_infrastructure_game_source_warcraft::GameSource;
        use keybind_infrastructure_template_catalog_memory::TemplateCatalog;
        use std::convert::Infallible;
        use warcraft_application::catalog::record::object::ObjectRecord;
        use warcraft_application::catalog::source::CatalogSource as _;
        use warcraft_infrastructure_catalog_source_json::CatalogSource;

        pub(crate) fn model_factory() -> KeyModel {
            object_model_factory(|_| {})
        }

        pub(crate) fn object_model_factory(
            change: impl Fn(&mut ObjectRecord<'static>),
        ) -> KeyModel {
            let catalog_record = CatalogSource::from(()).try_read_catalog();
            let mut catalog_record = catalog_record.expect("the embedded catalog is readable");
            catalog_record.objects.iter_mut().for_each(change);
            let game_catalog = warcraft_application::catalog::Catalog::from(catalog_record.clone());
            let game_source = GameSource::from((game_catalog, catalog_record));
            let Ok::<_, Infallible>(game_record) = game_source.try_read_game();
            let Ok::<_, Infallible>(templates) = TemplateCatalog::from(()).try_read_templates();
            let default_text = templates.default_template().text();
            let game_reference = GameReference::from((Catalog::from(game_record), default_text));
            KeyModel::from((game_reference, templates))
        }

        pub(crate) fn ability_factory(text: &'static str) -> SlotIdentity {
            let object_identity = ObjectIdentity::from(text);
            SlotIdentity::Ability {
                ability_identity: AbilityIdentity::from(object_identity),
            }
        }

        pub(crate) fn command_factory(text: &'static str) -> SlotIdentity {
            SlotIdentity::Command {
                command_identity: ObjectIdentity::from(text),
            }
        }

        pub(crate) fn answer<QueryType: Query>(
            key_model: &KeyModel,
            keys_text: &KeysText,
            query: &QueryType,
        ) -> QueryType::Output
        where
            KeyModel: KeyQueryModel<QueryType>,
        {
            KeyQueryModel::answer_query(key_model, keys_text, query)
        }

        pub(crate) fn change<CommandType: KeysCommand>(
            key_model: &KeyModel,
            keys_text: &KeysText,
            command: CommandType,
        ) -> (KeysText, CommandType::Outcome)
        where
            KeyModel: KeyChangeModel<CommandType>,
        {
            key_model.change_text(keys_text, command).into()
        }
    }

    #[test]
    fn a_present_text_is_parsed_once() {
        let key_model = fixture::model_factory();
        let keys_text = KeysText::from("[Ctr1]\nHotkey=9");

        let custom_keys = key_model.resolve_keys(&keys_text);
        let present_keys = key_model.present_keys.borrow().clone();

        let present_keys = present_keys.expect("the model has the present keys");
        assert_eq!(present_keys.keys_text, keys_text);
        assert_eq!(present_keys.custom_keys, custom_keys);
        assert_eq!(key_model.resolve_keys(&keys_text), custom_keys);
    }
}
