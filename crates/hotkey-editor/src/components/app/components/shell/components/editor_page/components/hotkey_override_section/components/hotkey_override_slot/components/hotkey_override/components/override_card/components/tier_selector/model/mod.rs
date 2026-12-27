use super::view::TierSelectorView;
use dioxus::prelude::{EventHandler, Props};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct TierSelectorModel {
    pub show: bool,
    pub label: String,
    pub on_previous: EventHandler<()>,
    pub on_next: EventHandler<()>,
}

impl From<&TierSelectorView> for TierSelectorModel {
    fn from(view: &TierSelectorView) -> Self {
        let TierSelectorView {
            show,
            label,
            on_previous,
            on_next,
        } = view.clone();
        Self {
            show,
            label,
            on_previous,
            on_next,
        }
    }
}

impl Layer for TierSelectorModel {
    type Layer = PresentationLayer;
}

impl Model for TierSelectorModel {
    type View = TierSelectorView;
}
