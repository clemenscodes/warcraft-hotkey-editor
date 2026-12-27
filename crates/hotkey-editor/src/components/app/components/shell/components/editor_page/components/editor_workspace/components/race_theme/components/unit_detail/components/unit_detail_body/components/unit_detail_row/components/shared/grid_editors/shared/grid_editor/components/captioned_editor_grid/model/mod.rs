use super::components::editor_grid::components::grid_editor_tile::EditorTile;
use super::view::CaptionedEditorGridView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;
use warcraft_keybinds::COMMAND_GRID_TILE_COUNT;

#[derive(Props, Clone, PartialEq)]
pub struct CaptionedEditorGridModel {
    pub heading: &'static str,
    pub(crate) tiles: [EditorTile; COMMAND_GRID_TILE_COUNT],
}

impl From<&CaptionedEditorGridView> for CaptionedEditorGridModel {
    fn from(view: &CaptionedEditorGridView) -> Self {
        let CaptionedEditorGridView { heading, tiles } = view.clone();
        Self { heading, tiles }
    }
}

impl Layer for CaptionedEditorGridModel {
    type Layer = PresentationLayer;
}

impl Model for CaptionedEditorGridModel {
    type View = CaptionedEditorGridView;
}
