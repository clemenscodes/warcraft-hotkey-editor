use super::view::CarrierBadgeView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct CarrierBadgeModel {
    pub count: usize,
    pub is_winner: bool,
}

impl From<&CarrierBadgeView> for CarrierBadgeModel {
    fn from(view: &CarrierBadgeView) -> Self {
        let CarrierBadgeView { count, is_winner } = view.clone();
        Self { count, is_winner }
    }
}

impl Layer for CarrierBadgeModel {
    type Layer = PresentationLayer;
}

impl Model for CarrierBadgeModel {
    type View = CarrierBadgeView;
}
