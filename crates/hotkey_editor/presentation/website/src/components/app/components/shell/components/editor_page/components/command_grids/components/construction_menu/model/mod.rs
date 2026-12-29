use super::view::ConstructionMenuView;
use crate::components::app::components::shell::components::editor_page::components::editor_workspace::components::race_theme::components::detail_view::components::detail_body::components::unit_detail_row::components::grid_editors::grid_editor::GridEditorView;
use domain_driven_design_application::model::Model;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::layer::Layer;

#[derive(Clone, PartialEq)]
pub struct ConstructionMenuModel {
    pub configuration: Option<GridEditorView>,
}

impl From<&ConstructionMenuView> for ConstructionMenuModel {
    fn from(view: &ConstructionMenuView) -> Self {
        let ConstructionMenuView { configuration } = view.clone();
        Self { configuration }
    }
}

impl Layer for ConstructionMenuModel {
    type Layer = PresentationLayer;
}

impl Model for ConstructionMenuModel {
    type View = ConstructionMenuView;
}
