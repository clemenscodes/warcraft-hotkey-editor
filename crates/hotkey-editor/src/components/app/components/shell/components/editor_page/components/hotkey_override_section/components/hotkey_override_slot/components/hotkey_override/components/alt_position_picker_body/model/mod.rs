use super::view::AltPositionPickerBodyView;
use dioxus::prelude::Props;

use crate::components::app::components::shell::components::editor_page::components::editor_workspace::components::race_theme::components::detail_view::components::detail_body::components::unit_detail_row::components::grid_editors::grid_editor::GridEditorView;
use domain_driven_design_core::model::Model;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::layer::Layer;

#[derive(Props, Clone, PartialEq)]
pub struct AltPositionPickerBodyModel {
    pub explainer_text: String,
    pub grid_config: GridEditorView,
}

impl From<&AltPositionPickerBodyView> for AltPositionPickerBodyModel {
    fn from(view: &AltPositionPickerBodyView) -> Self {
        let AltPositionPickerBodyView {
            explainer_text,
            grid_config,
        } = view.clone();
        Self {
            explainer_text,
            grid_config,
        }
    }
}

impl Layer for AltPositionPickerBodyModel {
    type Layer = PresentationLayer;
}

impl Model for AltPositionPickerBodyModel {
    type View = AltPositionPickerBodyView;
}
