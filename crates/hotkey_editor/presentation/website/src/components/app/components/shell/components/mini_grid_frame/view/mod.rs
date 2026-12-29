use crate::components::app::components::shell::components::board_tile::BoardTileView;
use dioxus::prelude::Props;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;
use hotkey_editor_application::grid::layout::GridLayout;

#[derive(Props, Clone, PartialEq)]
pub struct MiniGridFrameView {
    pub tiles: [BoardTileView; GridLayout::CELL_COUNT],
}

impl Layer for MiniGridFrameView {
    type Layer = PresentationLayer;
}

impl View for MiniGridFrameView {}
