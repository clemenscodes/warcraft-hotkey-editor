use super::view::IslandSidebarView;
use crate::components::app::components::shell::components::collisions_page::presentation::IslandView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct IslandSidebarModel {
    pub islands: Vec<IslandView>,
}

impl From<&IslandSidebarView> for IslandSidebarModel {
    fn from(view: &IslandSidebarView) -> Self {
        let IslandSidebarView { islands } = view.clone();
        Self { islands }
    }
}

impl Layer for IslandSidebarModel {
    type Layer = PresentationLayer;
}

impl Model for IslandSidebarModel {
    type View = IslandSidebarView;
}
