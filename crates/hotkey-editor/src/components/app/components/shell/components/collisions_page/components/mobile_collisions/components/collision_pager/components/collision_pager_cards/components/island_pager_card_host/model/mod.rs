use super::view::IslandPagerCardHostView;
use crate::components::app::components::shell::components::collisions_page::presentation::IslandView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct IslandPagerCardHostModel {
    pub island: IslandView,
}

impl From<&IslandPagerCardHostView> for IslandPagerCardHostModel {
    fn from(view: &IslandPagerCardHostView) -> Self {
        let IslandPagerCardHostView { island } = view.clone();
        Self { island }
    }
}

impl Layer for IslandPagerCardHostModel {
    type Layer = PresentationLayer;
}

impl Model for IslandPagerCardHostModel {
    type View = IslandPagerCardHostView;
}
