use dioxus::prelude::Signal;
use domain_driven_design_core::dispatch::Dispatch;
use domain_driven_design_core::service::SynchronousService;
use keybind_core_layout::GridLayout;
use keybind_core_layout::GridLayoutIdentity;

use hotkey_editor_application::aggregate_service::AggregateService;
use hotkey_editor_application::grid_layout::selection::GridLayoutSelection;
use hotkey_editor_infrastructure_repository_local_storage::grid_layout::GridLayoutRepository;

#[derive(Clone, Copy)]
pub struct GridLayoutService {
    aggregate_service: AggregateService<GridLayoutRepository>,
}

impl From<Signal<GridLayout>> for GridLayoutService {
    fn from(layout: Signal<GridLayout>) -> Self {
        let repository = GridLayoutRepository::from(layout);
        let aggregate_service = AggregateService::from(repository);
        Self { aggregate_service }
    }
}

impl GridLayoutService {
    pub fn select(&self, layout: GridLayout) {
        let command = GridLayoutSelection::from(layout);
        let identity = GridLayoutIdentity;
        let dispatch = Dispatch::from((identity, command));
        let dispatch_outcome = self.aggregate_service.try_dispatch_command(dispatch);
        dispatch_outcome.unwrap_or_default();
    }
}
