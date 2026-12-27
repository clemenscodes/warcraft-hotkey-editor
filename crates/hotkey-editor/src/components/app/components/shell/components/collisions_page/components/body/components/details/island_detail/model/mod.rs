use super::view::IslandDetailView;
use crate::components::app::components::shell::components::collisions_page::presentation::IslandView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct IslandDetailModel {
    pub islands: Vec<IslandView>,
}

impl From<&IslandDetailView> for IslandDetailModel {
    fn from(view: &IslandDetailView) -> Self {
        let IslandDetailView { islands } = view.clone();
        Self { islands }
    }
}

impl Layer for IslandDetailModel {
    type Layer = PresentationLayer;
}

impl Model for IslandDetailModel {
    type View = IslandDetailView;
}
