use super::view::MiniGridView;
use crate::components::app::components::shell::components::shared::grid_tile::GridTileView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;
use warcraft_keybinds::COMMAND_GRID_TILE_COUNT;

#[derive(Props, Clone, PartialEq)]
pub struct MiniGridModel {
    pub tiles: [GridTileView; COMMAND_GRID_TILE_COUNT],
}

impl From<&MiniGridView> for MiniGridModel {
    fn from(view: &MiniGridView) -> Self {
        let MiniGridView { tiles } = view.clone();
        Self { tiles }
    }
}

impl Layer for MiniGridModel {
    type Layer = PresentationLayer;
}

impl Model for MiniGridModel {
    type View = MiniGridView;
}
