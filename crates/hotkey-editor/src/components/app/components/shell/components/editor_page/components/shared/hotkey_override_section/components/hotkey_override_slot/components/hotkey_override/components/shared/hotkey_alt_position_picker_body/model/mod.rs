use super::view::HotkeyAltPositionPickerBodyView;
use dioxus::prelude::*;

use crate::components::app::components::shell::components::editor_page::components::editor_workspace::components::race_theme::components::unit_detail::components::unit_detail_body::components::unit_detail_row::components::shared::grid_editors::shared::grid_editor::GridEditorView;
use stack_domain_driven_design_core::model::Model;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::layer::Layer;

#[derive(Props, Clone, PartialEq)]
pub struct HotkeyAltPositionPickerBodyModel {
    pub explainer_text: String,
    pub grid_config: GridEditorView,
}

impl From<&HotkeyAltPositionPickerBodyView> for HotkeyAltPositionPickerBodyModel {
    fn from(view: &HotkeyAltPositionPickerBodyView) -> Self {
        let HotkeyAltPositionPickerBodyView {
            explainer_text,
            grid_config,
        } = view.clone();
        Self {
            explainer_text,
            grid_config,
        }
    }
}

impl Layer for HotkeyAltPositionPickerBodyModel {
    type Layer = PresentationLayer;
}

impl Model for HotkeyAltPositionPickerBodyModel {
    type View = HotkeyAltPositionPickerBodyView;
}
