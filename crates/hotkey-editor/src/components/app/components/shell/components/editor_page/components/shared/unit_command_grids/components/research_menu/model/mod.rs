use super::view::ResearchMenuView;
use crate::components::app::components::shell::components::editor_page::components::editor_workspace::components::race_theme::components::unit_detail::components::unit_detail_body::components::unit_detail_row::components::shared::grid_editors::shared::grid_editor::GridEditorView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::model::Model;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::layer::Layer;

#[derive(Props, Clone, PartialEq)]
pub struct ResearchMenuModel {
    pub config: Option<GridEditorView>,
}

impl From<&ResearchMenuView> for ResearchMenuModel {
    fn from(view: &ResearchMenuView) -> Self {
        let ResearchMenuView { config } = view.clone();
        Self { config }
    }
}

impl Layer for ResearchMenuModel {
    type Layer = PresentationLayer;
}

impl Model for ResearchMenuModel {
    type View = ResearchMenuView;
}
