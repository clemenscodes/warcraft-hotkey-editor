use crate::components::app::components::shell::components::board_tile::BoardTileView;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;
use keybind_core_layout::GridLayout;

#[derive(Props, Clone, PartialEq)]
pub struct MiniGridFrameView {
    pub tiles: [BoardTileView; GridLayout::CELL_COUNT],
}

impl Layer for MiniGridFrameView {
    type Layer = PresentationLayer;
}

impl View for MiniGridFrameView {}
