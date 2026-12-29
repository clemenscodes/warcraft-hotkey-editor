use super::view::AlternativePositionPickerBodyView;

use crate::components::app::components::shell::components::editor_page::components::editor_workspace::components::race_theme::components::detail_view::components::detail_body::components::unit_detail_row::components::grid_editors::grid_editor::GridEditorView;
use domain_driven_design_application::model::Model;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::layer::Layer;

#[derive(Clone, PartialEq)]
pub struct AlternativePositionPickerBodyModel {
    pub glossary_text: String,
    pub grid_configuration: GridEditorView,
}

impl From<&AlternativePositionPickerBodyView> for AlternativePositionPickerBodyModel {
    fn from(view: &AlternativePositionPickerBodyView) -> Self {
        let AlternativePositionPickerBodyView {
            glossary_text,
            grid_configuration,
        } = view.clone();
        Self {
            glossary_text,
            grid_configuration,
        }
    }
}

impl Layer for AlternativePositionPickerBodyModel {
    type Layer = PresentationLayer;
}

impl Model for AlternativePositionPickerBodyModel {
    type View = AlternativePositionPickerBodyView;
}
