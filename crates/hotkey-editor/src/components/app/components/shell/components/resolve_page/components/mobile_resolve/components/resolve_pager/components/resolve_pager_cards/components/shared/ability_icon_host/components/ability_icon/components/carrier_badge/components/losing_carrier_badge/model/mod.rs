use super::view::LosingCarrierBadgeView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct LosingCarrierBadgeModel {
    pub count: usize,
}

impl From<&LosingCarrierBadgeView> for LosingCarrierBadgeModel {
    fn from(view: &LosingCarrierBadgeView) -> Self {
        let LosingCarrierBadgeView { count } = view.clone();
        Self { count }
    }
}

impl Layer for LosingCarrierBadgeModel {
    type Layer = PresentationLayer;
}

impl Model for LosingCarrierBadgeModel {
    type View = LosingCarrierBadgeView;
}
