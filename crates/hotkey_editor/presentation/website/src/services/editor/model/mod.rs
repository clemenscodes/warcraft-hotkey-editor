use dioxus::prelude::{Signal, use_context, use_context_provider, use_signal};
use domain_driven_design_application::query::SynchronousQueryHandler;
use hotkey_editor_application::custom_keys::KeysEditor;
use hotkey_editor_application::custom_keys::KeysText;
use hotkey_editor_application::custom_keys::query::{NormalFormQuery, TextQuery};
use hotkey_editor_application::game::query::{ObjectQuery, SlotNameQuery};
use hotkey_editor_application::game::{GameGuide, GameObject};
use hotkey_editor_application::identity::ObjectIdentity;
use hotkey_editor_application::slot::SlotIdentity;
use hotkey_editor_infrastructure_game_model_warcraft::GameModel;
use hotkey_editor_infrastructure_key_model_keybind::KeyModel;
use hotkey_editor_infrastructure_repository_local_storage::custom_keys::CustomKeysRepository;
use keybind_application::game::reference::GameReference;
use keybind_application::game::source::GameSource as _;
use keybind_application::template::catalog::TemplateCatalog as _;
use keybind_infrastructure_game_source_warcraft::GameSource;
use keybind_infrastructure_template_catalog_memory::TemplateCatalog;
use std::convert::Infallible;
use warcraft_application::catalog::Catalog;
use warcraft_application::catalog::record::CatalogRecord;
use warcraft_application::catalog::source::CatalogSource as _;
use warcraft_infrastructure_catalog_source_json::CatalogSource;

#[derive(Clone)]
pub struct EditorModel {
    key_model: KeyModel,
    game_model: GameModel,
}

impl From<CatalogRecord<'static>> for EditorModel {
    fn from(catalog_record: CatalogRecord<'static>) -> Self {
        let catalog = Catalog::from(catalog_record.clone());
        let game_source = GameSource::from((catalog.clone(), catalog_record));
        let Ok::<_, Infallible>(game_record) = game_source.try_read_game();
        let Ok::<_, Infallible>(templates) = TemplateCatalog::from(()).try_read_templates();
        let default_text = templates.default_template().text();
        let game_reference = GameReference::from((
            keybind_application::catalog::Catalog::from(game_record),
            default_text,
        ));
        Self {
            key_model: KeyModel::from((game_reference, templates)),
            game_model: GameModel::from(catalog),
        }
    }
}

impl EditorModel {
    pub(crate) fn game_guide(&self) -> GameGuide<GameModel> {
        GameGuide::from(self.game_model.clone())
    }

    pub(crate) fn key_guide(&self) -> GameGuide<KeyModel> {
        GameGuide::from(self.key_model.clone())
    }

    pub(crate) fn keys_editor(
        &self,
        repository: CustomKeysRepository,
    ) -> KeysEditor<CustomKeysRepository, KeyModel> {
        KeysEditor::from((repository, self.key_model.clone()))
    }

    pub(crate) fn resolve_normal_form(&self, keys_text: KeysText) -> KeysText {
        let keys_editor = KeysEditor::from(((), self.key_model.clone()));
        keys_editor.resolve_query(TextQuery {
            keys_text,
            query: NormalFormQuery,
        })
    }

    pub(crate) fn maybe_object(&self, object_identity: ObjectIdentity) -> Option<GameObject> {
        self.game_guide()
            .resolve_query(ObjectQuery { object_identity })
    }

    pub(crate) fn resolve_slot_name(&self, slot_identity: SlotIdentity) -> String {
        self.key_guide()
            .resolve_query(SlotNameQuery { slot_identity })
    }
}

pub fn load_model() -> EditorModel {
    EditorModel::from(load_record())
}

pub(crate) fn load_record() -> CatalogRecord<'static> {
    let catalog_record = CatalogSource::from(()).try_read_catalog();
    catalog_record.expect("the embedded catalog is readable")
}

pub(crate) fn use_editor_model() -> Signal<EditorModel> {
    use_context()
}

pub(crate) fn use_editor_model_provider() -> Signal<EditorModel> {
    let context_model = use_context::<EditorModel>();
    let editor_model = use_signal(|| context_model);
    use_context_provider(|| editor_model)
}
