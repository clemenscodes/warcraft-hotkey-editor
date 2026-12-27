use super::view::UprootedMenuView;
use crate::components::app::components::shell::components::editor_page::components::editor_workspace::components::race_theme::components::unit_detail::components::unit_detail_body::components::unit_detail_row::components::shared::grid_editors::shared::grid_editor::GridEditorView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::model::Model;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::layer::Layer;

#[derive(Props, Clone, PartialEq)]
pub struct UprootedMenuModel {
    pub config: Option<GridEditorView>,
}

impl From<&UprootedMenuView> for UprootedMenuModel {
    fn from(view: &UprootedMenuView) -> Self {
        let UprootedMenuView { config } = view.clone();
        Self { config }
    }
}

impl Layer for UprootedMenuModel {
    type Layer = PresentationLayer;
}

impl Model for UprootedMenuModel {
    type View = UprootedMenuView;
}
