use super::view::MiniGridFrameView;
use crate::components::app::components::shell::components::board_tile::BoardTileView;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;
use warcraft_keybinds::COMMAND_GRID_TILE_COUNT;

#[derive(Props, Clone, PartialEq)]
pub struct MiniGridFrameModel {
    pub tiles: [BoardTileView; COMMAND_GRID_TILE_COUNT],
}

impl From<&MiniGridFrameView> for MiniGridFrameModel {
    fn from(view: &MiniGridFrameView) -> Self {
        let MiniGridFrameView { tiles } = view.clone();
        Self { tiles }
    }
}

impl Layer for MiniGridFrameModel {
    type Layer = PresentationLayer;
}

impl Model for MiniGridFrameModel {
    type View = MiniGridFrameView;
}
