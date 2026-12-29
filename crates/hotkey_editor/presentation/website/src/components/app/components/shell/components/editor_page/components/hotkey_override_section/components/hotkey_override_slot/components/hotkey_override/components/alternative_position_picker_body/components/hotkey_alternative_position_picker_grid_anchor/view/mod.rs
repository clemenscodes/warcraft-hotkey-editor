use dioxus::prelude::Props;
use crate::components::app::components::shell::components::editor_page::components::editor_workspace::components::race_theme::components::detail_view::components::detail_body::components::unit_detail_row::components::grid_editors::grid_editor::GridEditorView;
use domain_driven_design_application::view::View;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::layer::Layer;

#[derive(Props, Clone, PartialEq)]
pub struct HotkeyAlternativePositionPickerGridAnchorView {
    pub grid_configuration: GridEditorView,
}

impl Layer for HotkeyAlternativePositionPickerGridAnchorView {
    type Layer = PresentationLayer;
}

impl View for HotkeyAlternativePositionPickerGridAnchorView {}
