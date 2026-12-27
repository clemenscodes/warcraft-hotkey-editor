use super::view::RaceScopePanelView;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct RaceScopePanelModel {
    pub departure_state: bool,
}

impl From<&RaceScopePanelView> for RaceScopePanelModel {
    fn from(view: &RaceScopePanelView) -> Self {
        let RaceScopePanelView { departure_state } = *view;
        Self { departure_state }
    }
}

impl Layer for RaceScopePanelModel {
    type Layer = PresentationLayer;
}

impl Model for RaceScopePanelModel {
    type View = RaceScopePanelView;
}
