use crate::services::editor::model::EditorModel;
use dioxus::prelude::{ReadableExt, Signal};
use domain_driven_design_application::command::SynchronousCommandHandler;
use domain_driven_design_application::query::{Query, SynchronousQueryHandler};
use hotkey_editor_application::collision::CollisionSummary;
use hotkey_editor_application::collision::cross_unit::CrossUnitReport;
use hotkey_editor_application::collision::unit::UnitReport;
use hotkey_editor_application::custom_keys::KeysText;
use hotkey_editor_application::custom_keys::command::keys_import::BindingCount;
use hotkey_editor_application::custom_keys::command::{
    BindingSwap, ConflictResolution, HotkeyAssignment, KeysCommand, KeysImport, LayoutAdoption,
    SlotMove, SystemHotkeyAssignment,
};
use hotkey_editor_application::custom_keys::model::{KeyChangeModel, KeyQueryModel};
use hotkey_editor_application::custom_keys::query::slot_binding::SlotBinding;
use hotkey_editor_application::custom_keys::query::{
    CollisionSummaryQuery, CrossUnitCollisionQuery, ResolutionPreviewQuery, SlotBindingQuery,
    TemplateGalleryQuery, TextQuery, UnitCollisionQuery,
};
use hotkey_editor_application::grid::layout::GridLayout;
use hotkey_editor_application::hotkey::{HotkeyTarget, HotkeyToken};
use hotkey_editor_application::identity::ObjectIdentity;
use hotkey_editor_application::key::KeyCode;
use hotkey_editor_application::resolution::ResolutionPlan;
use hotkey_editor_application::template::TemplatePreview;
use hotkey_editor_infrastructure_key_model_keybind::KeyModel;
use hotkey_editor_infrastructure_repository_local_storage::custom_keys::CustomKeysRepository;

#[derive(Clone, Copy)]
pub struct CustomKeysService {
    keys: Signal<KeysText>,
    editor_model: Signal<EditorModel>,
}

impl From<(Signal<KeysText>, Signal<EditorModel>)> for CustomKeysService {
    fn from((keys, editor_model): (Signal<KeysText>, Signal<EditorModel>)) -> Self {
        Self { keys, editor_model }
    }
}

impl CustomKeysService {
    fn dispatch<CommandType>(&self, command: CommandType) -> CommandType::Outcome
    where
        CommandType: KeysCommand,
        KeyModel: KeyChangeModel<CommandType>,
    {
        let repository = CustomKeysRepository::from(self.keys);
        let keys_editor = self.editor_model.peek().keys_editor(repository);
        let Ok(outcome) = keys_editor.dispatch_command(command);
        outcome
    }

    fn answer_query<QueryType>(&self, keys_text: KeysText, query: QueryType) -> QueryType::Output
    where
        QueryType: Query,
        KeyModel: KeyQueryModel<QueryType>,
    {
        let repository = CustomKeysRepository::from(self.keys);
        let keys_editor = self.editor_model.peek().keys_editor(repository);
        keys_editor.resolve_query(TextQuery { keys_text, query })
    }

    pub(crate) fn resolve_query<QueryType>(&self, query: QueryType) -> QueryType::Output
    where
        QueryType: Query,
        KeyModel: KeyQueryModel<QueryType>,
    {
        let keys_text = self.keys.read().clone();
        self.answer_query(keys_text, query)
    }

    pub(crate) fn peek_query<QueryType>(&self, query: QueryType) -> QueryType::Output
    where
        QueryType: Query,
        KeyModel: KeyQueryModel<QueryType>,
    {
        let keys_text = self.keys.peek().clone();
        self.answer_query(keys_text, query)
    }

    pub(crate) fn resolve_template_previews(
        &self,
        gallery_query: TemplateGalleryQuery,
    ) -> Vec<TemplatePreview> {
        self.answer_query(KeysText::default(), gallery_query)
    }

    pub(crate) fn resolve_normal_form(&self, keys_text: KeysText) -> KeysText {
        self.editor_model.peek().resolve_normal_form(keys_text)
    }

    pub fn editor_model(&self) -> EditorModel {
        self.editor_model.read().clone()
    }

    pub fn adopt_grid_layout(&self, grid_layout: GridLayout) -> usize {
        self.dispatch(LayoutAdoption { grid_layout })
    }

    pub fn override_hotkey(&self, target: HotkeyTarget, hotkey_token: Option<HotkeyToken>) {
        self.dispatch(HotkeyAssignment {
            target,
            hotkey_token,
        });
    }

    pub fn move_slot(&self, slot_move: SlotMove) {
        self.dispatch(slot_move);
    }

    pub fn set_system_hotkey(&self, section: ObjectIdentity, key_code: KeyCode) {
        self.dispatch(SystemHotkeyAssignment { section, key_code });
    }

    pub fn swap_system_bindings(&self, source: ObjectIdentity, target: ObjectIdentity) {
        self.dispatch(BindingSwap { source, target });
    }

    pub fn resolve_conflicts(&self) -> ResolutionPlan {
        self.dispatch(ConflictResolution)
    }

    pub fn slot_binding(&self, section: ObjectIdentity) -> SlotBinding {
        let slot_binding = self.resolve_query(SlotBindingQuery { section });
        slot_binding.expect("every section of the dialog has a hotkey")
    }

    pub fn cross_unit_collisions(&self) -> CrossUnitReport {
        self.resolve_query(CrossUnitCollisionQuery)
    }

    pub fn unit_collisions(&self, grid_layout: GridLayout) -> UnitReport {
        self.resolve_query(UnitCollisionQuery { grid_layout })
    }

    pub fn resolve_preview(&self) -> ResolutionPlan {
        self.resolve_query(ResolutionPreviewQuery)
    }

    pub fn collision_summary(&self, grid_layout: GridLayout) -> CollisionSummary {
        self.resolve_query(CollisionSummaryQuery { grid_layout })
    }

    pub fn exported_text(&self) -> String {
        self.keys.read().to_string()
    }

    pub fn adopt_overlay(&self, overlay_text: &str) -> BindingCount {
        let text = String::from(overlay_text);
        self.dispatch(KeysImport { text })
    }
}
