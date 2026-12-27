use super::view::IslandDetailBodyView;
use crate::components::app::components::shell::components::collisions_page::presentation::IslandView;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct IslandDetailBodyModel {
    pub islands: Vec<IslandView>,
}

impl From<&IslandDetailBodyView> for IslandDetailBodyModel {
    fn from(view: &IslandDetailBodyView) -> Self {
        let IslandDetailBodyView { islands } = view.clone();
        Self { islands }
    }
}

impl Layer for IslandDetailBodyModel {
    type Layer = PresentationLayer;
}

impl Model for IslandDetailBodyModel {
    type View = IslandDetailBodyView;
}
