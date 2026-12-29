use super::components::editor_grid::components::grid_editor_tile::EditorTile;
use super::view::CaptionedEditorGridView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;
use hotkey_editor_application::grid::layout::GridLayout;

#[derive(Clone, PartialEq)]
pub struct CaptionedEditorGridModel {
    pub heading: &'static str,
    pub(crate) tiles: [EditorTile; GridLayout::CELL_COUNT],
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
