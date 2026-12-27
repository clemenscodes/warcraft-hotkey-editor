use dioxus::prelude::*;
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
use crate::services::customkeys::commands::apply_grid_layout_command::ApplyGridLayoutCommand;
use crate::services::customkeys::commands::move_slot_command::MoveSlotCommand;
use crate::services::customkeys::commands::resolve_conflicts_command::ResolveConflictsCommand;
use crate::services::customkeys::commands::set_hotkey_command::SetHotkeyCommand;
use crate::services::customkeys::commands::set_system_hotkey_command::SetSystemHotkeyCommand;
use crate::services::customkeys::commands::swap_system_bindings_command::SwapSystemBindingsCommand;
use crate::services::customkeys::queries::collision_summary_query::CollisionSummaryQuery;
use crate::services::customkeys::queries::cross_unit_collisions_query::CrossUnitCollisionsQuery;
use crate::services::customkeys::queries::resolve_preview_query::ResolvePreviewQuery;
use crate::services::customkeys::queries::slot_binding_query::SlotBindingQuery;
use crate::services::customkeys::queries::slot_binding_query::SlotBindingView;
use crate::services::customkeys::queries::unit_collisions_query::UnitCollisionsQuery;
use warcraft_keybinds::CascadePlan;
use warcraft_keybinds::CollisionSummary;
use warcraft_keybinds::CrossUnitCollisionReport;
use warcraft_keybinds::UnitCollisionReport;

#[derive(Clone, Copy)]
pub struct CustomKeysService {
    keys: Signal<Option<CustomKeys>>,
    repository: CustomKeysRepository,
}

impl CustomKeysService {
    pub fn new(keys: Signal<Option<CustomKeys>>) -> Self {
        let repository = CustomKeysRepository::new(keys);
        Self { keys, repository }
    }

    /// Every command reaches the aggregate through the repository, which
    /// writes the changed file to localStorage and then rebuilds the signal
    /// from it. The singleton aggregate is always stored after boot (R6), so
    /// the absence the repository could report does not occur, and the default
    /// outcome stands for it.
    fn dispatch<CommandType>(&self, command: CommandType) -> CommandType::Outcome
    where
        CommandType: Command<CustomKeys> + Send + 'static,
        CommandType::Outcome: Default + Send + 'static,
    {
        let identity = CustomKeysIdentity;
        let dispatch = Dispatch::from((identity, command));
        let dispatched = self.try_dispatch_command(dispatch);
        dispatched.unwrap_or_default()
    }

    pub fn keys(&self) -> ReadSignal<Option<CustomKeys>> {
        self.keys.into()
    }

    pub fn apply_grid_layout(&self, layout: GridLayout) -> usize {
        let command = ApplyGridLayoutCommand::new(layout);
        self.dispatch(command)
    }

    pub fn override_hotkey(&self, target: HotkeyTarget, token: Option<HotkeyToken>) {
        let command = SetHotkeyCommand::new(target, token);
        self.dispatch(command);
    }

    pub fn move_slot(&self, request: &MoveRequest<'_>) {
        let command = MoveSlotCommand::from(request);
        self.dispatch(command);
    }

    pub fn set_system_hotkey(&self, section_id: WarcraftObjectId, code: KeyCode) {
        let command = SetSystemHotkeyCommand::new(section_id, code);
        self.dispatch(command);
    }

    pub fn swap_system_bindings(&self, source_id: WarcraftObjectId, target_id: WarcraftObjectId) {
        let command = SwapSystemBindingsCommand::new(source_id, target_id);
        self.dispatch(command);
    }

    pub fn resolve_conflicts(&self) -> CascadePlan {
        let command = ResolveConflictsCommand;
        self.dispatch(command)
    }

    pub fn slot_binding(&self, section_id: WarcraftObjectId) -> SlotBindingView {
        let query = SlotBindingQuery::new(section_id);
        self.resolve_query(query)
    }

    pub fn cross_unit_collisions(&self) -> CrossUnitCollisionReport {
        let query = CrossUnitCollisionsQuery;
        self.resolve_query(query)
    }

    pub fn unit_collisions(&self, layout: GridLayout) -> UnitCollisionReport {
        let query = UnitCollisionsQuery::new(layout);
        self.resolve_query(query)
    }

    pub fn resolve_preview(&self) -> CascadePlan {
        let query = ResolvePreviewQuery;
        self.resolve_query(query)
    }

    pub fn collision_summary(&self, layout: GridLayout) -> CollisionSummary {
        let query = CollisionSummaryQuery::new(layout);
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

impl SynchronousQueryHandler<CrossUnitCollisionsQuery> for CustomKeysService {
    fn resolve_query(&self, query: CrossUnitCollisionsQuery) -> CrossUnitCollisionReport {
        let read_guard = self.keys.read();
        let custom_keys = read_guard.as_ref();
        query.answer(custom_keys)
    }
}

impl SynchronousQueryHandler<UnitCollisionsQuery> for CustomKeysService {
    fn resolve_query(&self, query: UnitCollisionsQuery) -> UnitCollisionReport {
        let read_guard = self.keys.read();
        let custom_keys = read_guard.as_ref();
        query.answer(custom_keys)
    }
}

impl SynchronousQueryHandler<ResolvePreviewQuery> for CustomKeysService {
    fn resolve_query(&self, query: ResolvePreviewQuery) -> CascadePlan {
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
