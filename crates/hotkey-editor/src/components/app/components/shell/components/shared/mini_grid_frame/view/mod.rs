use crate::components::app::components::shell::components::shared::grid_tile::GridTileView;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::view::View;
use warcraft_keybinds::COMMAND_GRID_TILE_COUNT;

#[derive(Clone, PartialEq)]
pub struct MiniGridFrameView {
    pub tiles: [GridTileView; COMMAND_GRID_TILE_COUNT],
}

impl Layer for MiniGridFrameView {
    type Layer = PresentationLayer;
}

impl View for MiniGridFrameView {}
