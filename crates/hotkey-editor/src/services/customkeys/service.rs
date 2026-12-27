use dioxus::prelude::{ReadSignal, ReadableExt, Signal};
use domain_driven_design_core::application_service::ApplicationService;
use domain_driven_design_core::command::Command;
use domain_driven_design_core::dispatch::Dispatch;
use domain_driven_design_core::layer::ApplicationLayer;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::query::SynchronousQueryHandler;
use domain_driven_design_core::repository::SynchronousRepository;
use domain_driven_design_core::service::SynchronousService;
use hotkey_editor_application::game_reference::GameReference;
use keybind_core_custom_keys::CustomKeys;
use keybind_core_custom_keys::CustomKeysIdentity;
use keybind_core_hotkey::HotkeyTarget;
use keybind_core_hotkey::HotkeyToken;
use keybind_core_layout::GridLayout;
use keybind_core_modification::normal_form::KeysImport;
use warcraft_core_identity::ObjectIdentity;
use warcraft_core_key::KeyCode;

use crate::persistence::custom_keys_persistence::CustomKeysPersistence;
use crate::repository::custom_keys_repository::CustomKeysRepository;
use hotkey_editor_application::custom_keys::command::binding_swap::BindingSwap;
use hotkey_editor_application::custom_keys::command::conflict_resolution::ConflictResolution;
use hotkey_editor_application::custom_keys::command::hotkey_assignment::HotkeyAssignment;
use hotkey_editor_application::custom_keys::command::layout_adoption::LayoutAdoption;
use hotkey_editor_application::custom_keys::command::slot_move::SlotMove;
use hotkey_editor_application::custom_keys::command::system_hotkey_assignment::SystemHotkeyAssignment;
use hotkey_editor_application::custom_keys::query::collision_summary::CollisionSummaryQuery;
use hotkey_editor_application::custom_keys::query::cross_unit_collision::CrossUnitCollisionQuery;
use hotkey_editor_application::custom_keys::query::resolution_preview::ResolutionPreviewQuery;
use hotkey_editor_application::custom_keys::query::slot_binding::SlotBindingQuery;
use hotkey_editor_application::custom_keys::query::slot_binding::SlotBindingView;
use hotkey_editor_application::custom_keys::query::unit_collision::UnitCollisionQuery;
use keybind_core_collision::CollisionSummary;
use keybind_core_collision::cross_unit_report::CrossUnitCollisionReport;
use keybind_core_collision::unit_report::UnitCollisionReport;
use keybind_core_conflict::plan::CascadePlan;

#[derive(Clone, Copy)]
pub struct CustomKeysService {
    keys: Signal<Option<CustomKeys>>,
    game_reference: Signal<GameReference>,
    repository: CustomKeysRepository,
}

impl From<(Signal<Option<CustomKeys>>, Signal<GameReference>)> for CustomKeysService {
    fn from((keys, game_reference): (Signal<Option<CustomKeys>>, Signal<GameReference>)) -> Self {
        let repository = CustomKeysRepository::from((keys, game_reference));
        Self {
            keys,
            game_reference,
            repository,
        }
    }
}

impl CustomKeysService {
    fn dispatch<CommandType>(&self, command: CommandType) -> CommandType::Outcome
    where
        CommandType: Command<CustomKeys> + Send + 'static,
        CommandType::Outcome: Default + Send + 'static,
    {
        let identity = CustomKeysIdentity;
        let dispatch = Dispatch::from((identity, command));
        let dispatch_outcome = self.try_dispatch_command(dispatch);
        dispatch_outcome.unwrap_or_default()
    }

    pub fn keys(&self) -> ReadSignal<Option<CustomKeys>> {
        self.keys.into()
    }

    pub fn apply_grid_layout(&self, layout: GridLayout) -> usize {
        let command = LayoutAdoption::from((self.game_reference(), layout));
        self.dispatch(command)
    }

    pub fn override_hotkey(&self, target: HotkeyTarget, token: Option<HotkeyToken>) {
        let command = HotkeyAssignment::from((self.game_reference(), target, token));
        self.dispatch(command);
    }

    pub fn game_reference(&self) -> GameReference {
        self.game_reference.read().clone()
    }

    pub fn move_slot(&self, slot_move: SlotMove) {
        self.dispatch(slot_move);
    }

    pub fn set_system_hotkey(&self, section_id: ObjectIdentity, code: KeyCode) {
        let command = SystemHotkeyAssignment::from((section_id, code));
        self.dispatch(command);
    }

    pub fn swap_system_bindings(&self, source_id: ObjectIdentity, target_id: ObjectIdentity) {
        let command = BindingSwap::from((source_id, target_id));
        self.dispatch(command);
    }

    pub fn resolve_conflicts(&self) -> CascadePlan {
        let command = ConflictResolution::from(self.game_reference());
        self.dispatch(command)
    }

    pub fn slot_binding(&self, section_id: ObjectIdentity) -> SlotBindingView {
        let query = SlotBindingQuery::from(section_id);
        self.resolve_query(query)
    }

    pub fn cross_unit_collisions(&self) -> CrossUnitCollisionReport {
        let query = CrossUnitCollisionQuery;
        self.resolve_query(query)
    }

    pub fn unit_collisions(&self, layout: GridLayout) -> UnitCollisionReport {
        let query = UnitCollisionQuery::from(layout);
        self.resolve_query(query)
    }

    pub fn resolve_preview(&self) -> CascadePlan {
        let query = ResolutionPreviewQuery;
        self.resolve_query(query)
    }

    pub fn collision_summary(&self, layout: GridLayout) -> CollisionSummary {
        let query = CollisionSummaryQuery::from(layout);
        self.resolve_query(query)
    }

    pub fn exported_text(&self) -> String {
        let _subscribe = self.keys.read();
        let stored_text = CustomKeysPersistence::load();
        stored_text.unwrap_or_default()
    }

    pub fn import_overlay(&self, overlay_text: &str) -> KeysImport {
        let keys_import = self.game_reference.peek().import_text(overlay_text);
        let imported_keys = keys_import.custom_keys().clone();
        let repository = self.repository();
        let Ok(()) = repository.try_save_aggregate(&imported_keys);
        keys_import
    }
}

impl Layer for CustomKeysService {
    type Layer = ApplicationLayer;
}

impl ApplicationService for CustomKeysService {}

impl SynchronousQueryHandler<SlotBindingQuery> for CustomKeysService {
    fn resolve_query(&self, query: SlotBindingQuery) -> SlotBindingView {
        let read_guard = self.keys.read();
        let custom_keys = read_guard.as_ref();
        query.answer(&self.game_reference.read(), custom_keys)
    }
}

impl SynchronousQueryHandler<CrossUnitCollisionQuery> for CustomKeysService {
    fn resolve_query(&self, query: CrossUnitCollisionQuery) -> CrossUnitCollisionReport {
        let read_guard = self.keys.read();
        let custom_keys = read_guard.as_ref();
        query.answer(&self.game_reference.read(), custom_keys)
    }
}

impl SynchronousQueryHandler<UnitCollisionQuery> for CustomKeysService {
    fn resolve_query(&self, query: UnitCollisionQuery) -> UnitCollisionReport {
        let read_guard = self.keys.read();
        let custom_keys = read_guard.as_ref();
        query.answer(&self.game_reference.read(), custom_keys)
    }
}

impl SynchronousQueryHandler<ResolutionPreviewQuery> for CustomKeysService {
    fn resolve_query(&self, query: ResolutionPreviewQuery) -> CascadePlan {
        let read_guard = self.keys.read();
        let custom_keys = read_guard.as_ref();
        query.answer(&self.game_reference.read(), custom_keys)
    }
}

impl SynchronousQueryHandler<CollisionSummaryQuery> for CustomKeysService {
    fn resolve_query(&self, query: CollisionSummaryQuery) -> CollisionSummary {
        let read_guard = self.keys.read();
        let custom_keys = read_guard.as_ref();
        query.answer(&self.game_reference.read(), custom_keys)
    }
}

impl SynchronousService<CustomKeys> for CustomKeysService {
    type Repository = CustomKeysRepository;

    fn repository(&self) -> &Self::Repository {
        &self.repository
    }
}
