use super::view::TierSelectorView;
use dioxus::prelude::EventHandler;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct TierSelectorModel {
    pub visibility: bool,
    pub label: String,
    pub previous_handler: EventHandler<()>,
    pub next_handler: EventHandler<()>,
}

impl From<&TierSelectorView> for TierSelectorModel {
    fn from(view: &TierSelectorView) -> Self {
        let TierSelectorView {
            visibility,
            label,
            previous_handler,
            next_handler,
        } = view.clone();
        Self {
            visibility,
            label,
            previous_handler,
            next_handler,
        }
    }
}

impl Layer for TierSelectorModel {
    type Layer = PresentationLayer;
}

impl Model for TierSelectorModel {
    type View = TierSelectorView;
}
