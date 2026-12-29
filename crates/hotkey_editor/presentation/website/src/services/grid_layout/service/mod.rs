use dioxus::prelude::Signal;
use domain_driven_design_application::command::SynchronousCommandHandler;
use hotkey_editor_application::grid::layout::{GridLayout, LayoutSelection, LayoutService};
use hotkey_editor_infrastructure_repository_local_storage::grid_layout::GridLayoutRepository;

#[derive(Clone, Copy)]
pub struct GridLayoutService {
    layout_service: LayoutService<GridLayoutRepository>,
}

impl From<Signal<GridLayout>> for GridLayoutService {
    fn from(layout: Signal<GridLayout>) -> Self {
        let repository = GridLayoutRepository::from(layout);
        let layout_service = LayoutService::from(repository);
        Self { layout_service }
    }
}

impl GridLayoutService {
    pub fn select(&self, grid_layout: GridLayout) {
        let selection = LayoutSelection { grid_layout };
        let Ok(()) = self.layout_service.dispatch_command(selection);
    }
}
