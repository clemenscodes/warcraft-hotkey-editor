use super::view::UprootedMenuView;
use crate::components::app::components::shell::components::editor_page::components::editor_workspace::components::race_theme::components::detail_view::components::detail_body::components::unit_detail_row::components::grid_editors::grid_editor::GridEditorView;
use domain_driven_design_application::model::Model;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::layer::Layer;

#[derive(Clone, PartialEq)]
pub struct UprootedMenuModel {
    pub configuration: Option<GridEditorView>,
}

impl From<&UprootedMenuView> for UprootedMenuModel {
    fn from(view: &UprootedMenuView) -> Self {
        let UprootedMenuView { configuration } = view.clone();
        Self { configuration }
    }
}

impl Layer for UprootedMenuModel {
    type Layer = PresentationLayer;
}

impl Model for UprootedMenuModel {
    type View = UprootedMenuView;
}
