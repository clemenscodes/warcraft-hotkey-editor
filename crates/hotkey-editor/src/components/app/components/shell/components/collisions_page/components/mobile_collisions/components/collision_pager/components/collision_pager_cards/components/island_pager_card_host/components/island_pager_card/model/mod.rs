use super::view::IslandPagerCardView;
use crate::components::app::components::shell::components::collisions_page::presentation::IslandView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct IslandPagerCardModel {
    pub island: IslandView,
}

impl From<&IslandPagerCardView> for IslandPagerCardModel {
    fn from(view: &IslandPagerCardView) -> Self {
        let IslandPagerCardView { island } = view.clone();
        Self { island }
    }
}

impl Layer for IslandPagerCardModel {
    type Layer = PresentationLayer;
}

impl Model for IslandPagerCardModel {
    type View = IslandPagerCardView;
}
