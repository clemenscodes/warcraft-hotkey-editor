use super::view::TierStepperView;
use dioxus::prelude::EventHandler;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct TierStepperModel {
    pub label: String,
    pub previous_handler: EventHandler<()>,
    pub next_handler: EventHandler<()>,
}

impl From<&TierStepperView> for TierStepperModel {
    fn from(view: &TierStepperView) -> Self {
        let TierStepperView {
            label,
            previous_handler,
            next_handler,
        } = view.clone();
        Self {
            label,
            previous_handler,
            next_handler,
        }
    }
}

impl Layer for TierStepperModel {
    type Layer = PresentationLayer;
}

impl Model for TierStepperModel {
    type View = TierStepperView;
}
