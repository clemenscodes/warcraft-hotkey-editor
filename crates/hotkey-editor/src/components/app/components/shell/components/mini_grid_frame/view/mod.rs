use crate::components::app::components::shell::components::board_tile::BoardTileView;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;
use warcraft_keybinds::COMMAND_GRID_TILE_COUNT;

#[derive(Clone, PartialEq)]
pub struct MiniGridFrameView {
    pub tiles: [BoardTileView; COMMAND_GRID_TILE_COUNT],
}

impl Layer for MiniGridFrameView {
    type Layer = PresentationLayer;
}

impl View for MiniGridFrameView {}
