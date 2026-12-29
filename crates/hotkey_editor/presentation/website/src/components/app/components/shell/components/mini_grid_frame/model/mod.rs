use super::view::MiniGridFrameView;
use crate::components::app::components::shell::components::board_tile::BoardTileView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;
use hotkey_editor_application::grid::layout::GridLayout;

#[derive(Clone, PartialEq)]
pub struct MiniGridFrameModel {
    pub tiles: [BoardTileView; GridLayout::CELL_COUNT],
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
