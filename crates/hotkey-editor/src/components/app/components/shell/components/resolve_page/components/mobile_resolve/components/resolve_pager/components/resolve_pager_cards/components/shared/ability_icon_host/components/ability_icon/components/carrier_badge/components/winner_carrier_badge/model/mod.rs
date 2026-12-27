use super::view::WinnerCarrierBadgeView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct WinnerCarrierBadgeModel {
    pub count: usize,
}

impl From<&WinnerCarrierBadgeView> for WinnerCarrierBadgeModel {
    fn from(view: &WinnerCarrierBadgeView) -> Self {
        let WinnerCarrierBadgeView { count } = view.clone();
        Self { count }
    }
}

impl Layer for WinnerCarrierBadgeModel {
    type Layer = PresentationLayer;
}

impl Model for WinnerCarrierBadgeModel {
    type View = WinnerCarrierBadgeView;
}
