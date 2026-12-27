use dioxus::prelude::{ReadSignal, Signal};
use stack_domain_driven_design_core::application_service::ApplicationService;
use stack_domain_driven_design_core::dispatch::Dispatch;
use stack_domain_driven_design_core::layer::ApplicationLayer;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::service::SynchronousService;
use warcraft_keybinds::GridLayout;
use warcraft_keybinds::GridLayoutIdentity;

use crate::repository::grid_layout_repository::GridLayoutRepository;
use hotkey_editor_application::grid_layout::selection::GridLayoutSelection;

#[derive(Clone, Copy)]
pub struct GridLayoutService {
    layout: Signal<GridLayout>,
    repository: GridLayoutRepository,
}

impl From<Signal<GridLayout>> for GridLayoutService {
    fn from(layout: Signal<GridLayout>) -> Self {
        let repository = GridLayoutRepository::from(layout);
        Self { layout, repository }
    }
}

impl GridLayoutService {
    pub fn layout(&self) -> ReadSignal<GridLayout> {
        self.layout.into()
    }

    pub fn select(&self, layout: GridLayout) {
        let command = GridLayoutSelection::from(layout);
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
