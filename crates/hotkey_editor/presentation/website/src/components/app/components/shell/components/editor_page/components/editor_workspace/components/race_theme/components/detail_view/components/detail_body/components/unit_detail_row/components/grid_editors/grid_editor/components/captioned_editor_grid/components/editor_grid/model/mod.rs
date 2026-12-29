use super::components::grid_editor_tile::EditorTile;
use super::view::EditorGridView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;
use hotkey_editor_application::grid::layout::GridLayout;

#[derive(Clone, PartialEq)]
pub struct EditorGridModel {
    pub(crate) tiles: [EditorTile; GridLayout::CELL_COUNT],
}

impl From<&EditorGridView> for EditorGridModel {
    fn from(view: &EditorGridView) -> Self {
        let EditorGridView { tiles } = view.clone();
        Self { tiles }
    }
}

impl Layer for EditorGridModel {
    type Layer = PresentationLayer;
}

impl Model for EditorGridModel {
    type View = EditorGridView;
}
