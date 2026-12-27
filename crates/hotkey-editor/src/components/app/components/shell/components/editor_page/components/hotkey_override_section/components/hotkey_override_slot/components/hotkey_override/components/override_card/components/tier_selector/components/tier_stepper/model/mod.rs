use super::view::TierStepperView;
use dioxus::prelude::{EventHandler, Props};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct TierStepperModel {
    pub label: String,
    pub on_previous: EventHandler<()>,
    pub on_next: EventHandler<()>,
}

impl From<&TierStepperView> for TierStepperModel {
    fn from(view: &TierStepperView) -> Self {
        let TierStepperView {
            label,
            on_previous,
            on_next,
        } = view.clone();
        Self {
            label,
            on_previous,
            on_next,
        }
    }
}

impl Layer for TierStepperModel {
    type Layer = PresentationLayer;
}

impl Model for TierStepperModel {
    type View = TierStepperView;
}
