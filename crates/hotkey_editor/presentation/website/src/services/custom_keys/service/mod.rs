use dioxus::prelude::{ReadableExt, Signal};
use domain_driven_design_core::command::Command;
use domain_driven_design_core::dispatch::Dispatch;
use domain_driven_design_core::repository::SynchronousRepository;
use domain_driven_design_core::service::SynchronousService;
use hotkey_editor_application::aggregate_service::AggregateService;
use hotkey_editor_application::game_reference::GameReference;
use keybind_core_custom_keys::CustomKeys;
use keybind_core_custom_keys::CustomKeysIdentity;
use keybind_core_hotkey::HotkeyTarget;
use keybind_core_hotkey::HotkeyToken;
use keybind_core_layout::GridLayout;
use keybind_core_modification::normal_form::KeysImport;
use warcraft_core_identity::ObjectIdentity;
use warcraft_core_key::KeyCode;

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
use hotkey_editor_infrastructure_repository_local_storage::custom_keys::CustomKeysRepository;
use hotkey_editor_infrastructure_repository_local_storage::custom_keys::persistence::CustomKeysPersistence;
use keybind_core_collision::CollisionSummary;
use keybind_core_collision::cross_unit_report::CrossUnitCollisionReport;
use keybind_core_collision::unit_report::UnitCollisionReport;
use keybind_core_conflict::plan::CascadePlan;

#[derive(Clone, Copy)]
pub struct CustomKeysService {
    keys: Signal<CustomKeys>,
    game_reference: Signal<GameReference>,
    aggregate_service: AggregateService<CustomKeysRepository>,
}

impl From<(Signal<CustomKeys>, Signal<GameReference>)> for CustomKeysService {
    fn from((keys, game_reference): (Signal<CustomKeys>, Signal<GameReference>)) -> Self {
        let repository = CustomKeysRepository::from(keys);
        let aggregate_service = AggregateService::from(repository);
        Self {
            keys,
            game_reference,
            aggregate_service,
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
        let dispatch_outcome = self.aggregate_service.try_dispatch_command(dispatch);
        dispatch_outcome.unwrap_or_default()
    }

    pub fn adopt_grid_layout(&self, layout: GridLayout) -> usize {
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

    pub fn set_system_hotkey(&self, section_identity: ObjectIdentity, code: KeyCode) {
        let command = SystemHotkeyAssignment::from((section_identity, code));
        self.dispatch(command);
    }

    pub fn swap_system_bindings(
        &self,
        source_identity: ObjectIdentity,
        target_identity: ObjectIdentity,
    ) {
        let command = BindingSwap::from((source_identity, target_identity));
        self.dispatch(command);
    }

    pub fn resolve_conflicts(&self) -> CascadePlan {
        let command = ConflictResolution::from(self.game_reference());
        self.dispatch(command)
    }

    pub fn slot_binding(&self, section_identity: ObjectIdentity) -> SlotBindingView {
        let query = SlotBindingQuery::from(section_identity);
        query.answer(&self.game_reference.read(), &self.keys.read())
    }

    pub fn cross_unit_collisions(&self) -> CrossUnitCollisionReport {
        let query = CrossUnitCollisionQuery;
        query.answer(&self.game_reference.read(), &self.keys.read())
    }

    pub fn unit_collisions(&self, layout: GridLayout) -> UnitCollisionReport {
        let query = UnitCollisionQuery::from(layout);
        query.answer(&self.game_reference.read(), &self.keys.read())
    }

    pub fn resolve_preview(&self) -> CascadePlan {
        let query = ResolutionPreviewQuery;
        query.answer(&self.game_reference.read(), &self.keys.read())
    }

    pub fn collision_summary(&self, layout: GridLayout) -> CollisionSummary {
        let query = CollisionSummaryQuery::from(layout);
        query.answer(&self.game_reference.read(), &self.keys.read())
    }

    pub fn exported_text(&self) -> String {
        let _subscribe = self.keys.read();
        let stored_text = CustomKeysPersistence::load();
        stored_text.unwrap_or_default()
    }

    pub fn adopt_overlay(&self, overlay_text: &str) -> KeysImport {
        let keys_import = self.game_reference.peek().import_text(overlay_text);
        let imported_keys = keys_import.custom_keys().clone();
        let repository = self.aggregate_service.repository();
        let Ok(()) = repository.try_save_aggregate(&imported_keys);
        keys_import
    }
}
