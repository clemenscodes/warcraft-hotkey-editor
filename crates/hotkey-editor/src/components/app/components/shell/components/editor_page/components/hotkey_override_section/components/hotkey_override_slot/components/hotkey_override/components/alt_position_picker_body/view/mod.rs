use crate::components::app::components::shell::components::editor_page::components::editor_workspace::components::race_theme::components::detail_view::components::detail_body::components::unit_detail_row::components::grid_editors::grid_editor::GridEditorView;
use domain_driven_design_core::view::View;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::layer::Layer;

#[derive(Clone, PartialEq)]
pub struct AltPositionPickerBodyView {
    pub explainer_text: String,
    pub grid_config: GridEditorView,
}

impl Layer for AltPositionPickerBodyView {
    type Layer = PresentationLayer;
}

impl View for AltPositionPickerBodyView {}
