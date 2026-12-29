use super::view::MiniGridView;
use crate::components::app::components::shell::components::board_tile::BoardTileView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;
use hotkey_editor_application::grid::layout::GridLayout;

#[derive(Clone, PartialEq)]
pub struct MiniGridModel {
    pub tiles: [BoardTileView; GridLayout::CELL_COUNT],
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
