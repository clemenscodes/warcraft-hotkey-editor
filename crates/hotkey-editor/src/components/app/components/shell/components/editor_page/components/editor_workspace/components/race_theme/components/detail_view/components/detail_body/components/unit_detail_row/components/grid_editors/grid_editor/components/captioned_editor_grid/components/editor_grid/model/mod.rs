use super::components::grid_editor_tile::EditorTile;
use super::view::EditorGridView;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;
use keybind_core_layout::GridLayout;

#[derive(Props, Clone, PartialEq)]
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
