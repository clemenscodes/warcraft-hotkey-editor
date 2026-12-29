use super::view::HotkeyAlternativePositionPickerGridAnchorView;

use crate::components::app::components::shell::components::editor_page::components::editor_workspace::components::race_theme::components::detail_view::components::detail_body::components::unit_detail_row::components::grid_editors::grid_editor::GridEditorView;
use domain_driven_design_application::model::Model;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::layer::Layer;

#[derive(Clone, PartialEq)]
pub struct HotkeyAlternativePositionPickerGridAnchorModel {
    pub grid_configuration: GridEditorView,
}

impl From<&HotkeyAlternativePositionPickerGridAnchorModel> for GridEditorView {
    fn from(props: &HotkeyAlternativePositionPickerGridAnchorModel) -> Self {
        props.grid_configuration.clone()
    }
}

impl From<&HotkeyAlternativePositionPickerGridAnchorView>
    for HotkeyAlternativePositionPickerGridAnchorModel
{
    fn from(view: &HotkeyAlternativePositionPickerGridAnchorView) -> Self {
        let HotkeyAlternativePositionPickerGridAnchorView { grid_configuration } = view.clone();
        Self { grid_configuration }
    }
}

impl Layer for HotkeyAlternativePositionPickerGridAnchorModel {
    type Layer = PresentationLayer;
}

impl Model for HotkeyAlternativePositionPickerGridAnchorModel {
    type View = HotkeyAlternativePositionPickerGridAnchorView;
}
