use super::view::RaceScopePanelView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct RaceScopePanelModel {
    pub leaving: bool,
}

impl From<&RaceScopePanelView> for RaceScopePanelModel {
    fn from(view: &RaceScopePanelView) -> Self {
        let RaceScopePanelView { leaving } = *view;
        Self { leaving }
    }
}

impl Layer for RaceScopePanelModel {
    type Layer = PresentationLayer;
}

impl Model for RaceScopePanelModel {
    type View = RaceScopePanelView;
}
