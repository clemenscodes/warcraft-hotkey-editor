use super::view::RaceScopePanelView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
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
