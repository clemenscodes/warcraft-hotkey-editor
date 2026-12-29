use super::view::ResearchMenuView;
use crate::components::app::components::shell::components::editor_page::components::editor_workspace::components::race_theme::components::detail_view::components::detail_body::components::unit_detail_row::components::grid_editors::grid_editor::GridEditorView;
use domain_driven_design_application::model::Model;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::layer::Layer;

#[derive(Clone, PartialEq)]
pub struct ResearchMenuModel {
    pub configuration: Option<GridEditorView>,
}

impl From<&ResearchMenuView> for ResearchMenuModel {
    fn from(view: &ResearchMenuView) -> Self {
        let ResearchMenuView { configuration } = view.clone();
        Self { configuration }
    }
}

impl Layer for ResearchMenuModel {
    type Layer = PresentationLayer;
}

impl Model for ResearchMenuModel {
    type View = ResearchMenuView;
}
