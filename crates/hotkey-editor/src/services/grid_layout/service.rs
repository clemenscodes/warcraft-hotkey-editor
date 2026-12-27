use dioxus::prelude::{ReadSignal, Signal};
use stack_domain_driven_design_core::application_service::ApplicationService;
use stack_domain_driven_design_core::dispatch::Dispatch;
use stack_domain_driven_design_core::layer::ApplicationLayer;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::service::SynchronousService;
use warcraft_keybinds::GridLayout;
use warcraft_keybinds::GridLayoutIdentity;

use crate::repository::grid_layout_repository::GridLayoutRepository;
use crate::services::grid_layout::commands::select_grid_layout_command::SelectGridLayoutCommand;

#[derive(Clone, Copy)]
pub struct GridLayoutService {
    layout: Signal<GridLayout>,
    repository: GridLayoutRepository,
}

impl GridLayoutService {
    pub fn new(layout: Signal<GridLayout>) -> Self {
        let repository = GridLayoutRepository::new(layout);
        Self { layout, repository }
    }

    pub fn layout(&self) -> ReadSignal<GridLayout> {
        self.layout.into()
    }

    pub fn select(&self, layout: GridLayout) {
        let command = SelectGridLayoutCommand::new(layout);
        let identity = GridLayoutIdentity;
        let dispatch = Dispatch::from((identity, command));
        let dispatch_outcome = self.try_dispatch_command(dispatch);
        dispatch_outcome.unwrap_or_default();
    }
}

impl Layer for GridLayoutService {
    type Layer = ApplicationLayer;
}

impl ApplicationService for GridLayoutService {}

impl SynchronousService<GridLayout> for GridLayoutService {
    type Repository = GridLayoutRepository;

    fn repository(&self) -> &Self::Repository {
        &self.repository
    }
}
