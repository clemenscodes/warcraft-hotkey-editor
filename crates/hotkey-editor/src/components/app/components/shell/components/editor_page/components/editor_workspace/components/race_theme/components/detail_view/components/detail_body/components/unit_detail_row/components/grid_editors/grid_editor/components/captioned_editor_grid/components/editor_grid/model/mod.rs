use super::components::grid_editor_tile::EditorTile;
use super::view::EditorGridView;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;
use warcraft_keybinds::COMMAND_GRID_TILE_COUNT;

#[derive(Props, Clone, PartialEq)]
pub struct EditorGridModel {
    pub(crate) tiles: [EditorTile; COMMAND_GRID_TILE_COUNT],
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
