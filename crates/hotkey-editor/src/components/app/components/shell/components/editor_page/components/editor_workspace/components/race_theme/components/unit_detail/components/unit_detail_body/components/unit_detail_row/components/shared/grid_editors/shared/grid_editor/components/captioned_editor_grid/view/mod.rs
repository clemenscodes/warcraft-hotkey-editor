use super::components::editor_grid::components::grid_editor_tile::EditorTile;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::view::View;
use warcraft_keybinds::COMMAND_GRID_TILE_COUNT;

#[derive(Clone, PartialEq)]
pub struct CaptionedEditorGridView {
    pub heading: &'static str,
    pub(crate) tiles: [EditorTile; COMMAND_GRID_TILE_COUNT],
}

impl Layer for CaptionedEditorGridView {
    type Layer = PresentationLayer;
}

impl View for CaptionedEditorGridView {}
