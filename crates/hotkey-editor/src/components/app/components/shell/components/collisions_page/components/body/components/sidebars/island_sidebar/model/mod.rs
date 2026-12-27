use super::view::IslandSidebarView;
use crate::components::app::components::shell::components::collisions_page::presentation::IslandView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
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
