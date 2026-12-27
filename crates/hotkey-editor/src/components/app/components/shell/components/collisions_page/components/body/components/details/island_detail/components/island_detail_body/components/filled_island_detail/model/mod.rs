use super::view::FilledIslandDetailView;
use crate::components::app::components::shell::components::collisions_page::presentation::IslandView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct FilledIslandDetailModel {
    pub island: IslandView,
}

impl From<&FilledIslandDetailView> for FilledIslandDetailModel {
    fn from(view: &FilledIslandDetailView) -> Self {
        let FilledIslandDetailView { island } = view.clone();
        Self { island }
    }
}

impl Layer for FilledIslandDetailModel {
    type Layer = PresentationLayer;
}

impl Model for FilledIslandDetailModel {
    type View = FilledIslandDetailView;
}
