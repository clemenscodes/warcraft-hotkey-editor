use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::view::View;
use warcraft_keybinds::{COMMAND_GRID_TILE_COUNT, RenderedTile};

#[derive(Clone, PartialEq)]
pub struct PreviewGridView {
    pub tiles: [RenderedTile; COMMAND_GRID_TILE_COUNT],
}

impl Layer for PreviewGridView {
    type Layer = PresentationLayer;
}

impl View for PreviewGridView {}
