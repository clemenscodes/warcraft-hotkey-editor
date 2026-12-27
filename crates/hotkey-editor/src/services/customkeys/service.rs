use dioxus::prelude::{ReadSignal, ReadableExt, Signal};
use stack_domain_driven_design_core::application_service::ApplicationService;
use stack_domain_driven_design_core::command::Command;
use stack_domain_driven_design_core::dispatch::Dispatch;
use stack_domain_driven_design_core::layer::ApplicationLayer;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::query::SynchronousQueryHandler;
use stack_domain_driven_design_core::repository::SynchronousRepository;
use stack_domain_driven_design_core::service::SynchronousService;
use warcraft_keybinds::CustomKeys;
use warcraft_keybinds::CustomKeysIdentity;
use warcraft_keybinds::GridLayout;
use warcraft_keybinds::HotkeyTarget;
use warcraft_keybinds::HotkeyToken;
use warcraft_keybinds::ImportOutcome;
use warcraft_keybinds::KeyCode;
use warcraft_keybinds::MoveRequest;
use warcraft_keybinds::WarcraftObjectId;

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
use warcraft_keybinds::CascadePlan;
use warcraft_keybinds::CollisionSummary;
use warcraft_keybinds::CrossUnitCollisionReport;
use warcraft_keybinds::UnitCollisionReport;

#[derive(Clone, Copy)]
pub struct CustomKeysService {
    keys: Signal<Option<CustomKeys>>,
    repository: CustomKeysRepository,
}

impl From<Signal<Option<CustomKeys>>> for CustomKeysService {
    fn from(keys: Signal<Option<CustomKeys>>) -> Self {
        let repository = CustomKeysRepository::from(keys);
        Self { keys, repository }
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
        let command = LayoutAdoption::from(layout);
        self.dispatch(command)
    }

    pub fn override_hotkey(&self, target: HotkeyTarget, token: Option<HotkeyToken>) {
        let command = HotkeyAssignment::from((target, token));
        self.dispatch(command);
    }

    pub fn move_slot(&self, request: &MoveRequest<'_>) {
        let command = SlotMove::from(request);
        self.dispatch(command);
    }

    pub fn set_system_hotkey(&self, section_id: WarcraftObjectId, code: KeyCode) {
        let command = SystemHotkeyAssignment::from((section_id, code));
        self.dispatch(command);
    }

    pub fn swap_system_bindings(&self, source_id: WarcraftObjectId, target_id: WarcraftObjectId) {
        let command = BindingSwap::from((source_id, target_id));
        self.dispatch(command);
    }

    pub fn resolve_conflicts(&self) -> CascadePlan {
        let command = ConflictResolution;
        self.dispatch(command)
    }

    pub fn slot_binding(&self, section_id: WarcraftObjectId) -> SlotBindingView {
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

    pub fn import_overlay(&self, overlay_text: &str) -> ImportOutcome {
        let outcome = CustomKeys::import_overlay(overlay_text);
        let imported_outcome = outcome.clone();
        let imported_keys = imported_outcome.into_keys();
        let repository = self.repository();
        let Ok(()) = repository.try_save_aggregate(&imported_keys);
        outcome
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
        query.answer(custom_keys)
    }
}

impl SynchronousQueryHandler<CrossUnitCollisionQuery> for CustomKeysService {
    fn resolve_query(&self, query: CrossUnitCollisionQuery) -> CrossUnitCollisionReport {
        let read_guard = self.keys.read();
        let custom_keys = read_guard.as_ref();
        query.answer(custom_keys)
    }
}

impl SynchronousQueryHandler<UnitCollisionQuery> for CustomKeysService {
    fn resolve_query(&self, query: UnitCollisionQuery) -> UnitCollisionReport {
        let read_guard = self.keys.read();
        let custom_keys = read_guard.as_ref();
        query.answer(custom_keys)
    }
}

impl SynchronousQueryHandler<ResolutionPreviewQuery> for CustomKeysService {
    fn resolve_query(&self, query: ResolutionPreviewQuery) -> CascadePlan {
        let read_guard = self.keys.read();
        let custom_keys = read_guard.as_ref();
        query.answer(custom_keys)
    }
}

impl SynchronousQueryHandler<CollisionSummaryQuery> for CustomKeysService {
    fn resolve_query(&self, query: CollisionSummaryQuery) -> CollisionSummary {
        let read_guard = self.keys.read();
        let custom_keys = read_guard.as_ref();
        query.answer(custom_keys)
    }
}

impl SynchronousService<CustomKeys> for CustomKeysService {
    type Repository = CustomKeysRepository;

    fn repository(&self) -> &Self::Repository {
        &self.repository
    }
}
