use super::view::CreditLineView;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct CreditLineModel {
    pub lead: &'static str,
    pub tail: &'static str,
    pub heart: &'static str,
}

impl From<&CreditLineView> for CreditLineModel {
    fn from(view: &CreditLineView) -> Self {
        let CreditLineView { lead, tail, heart } = view.clone();
        Self { lead, tail, heart }
    }
}

impl Layer for CreditLineModel {
    type Layer = PresentationLayer;
}

impl Model for CreditLineModel {
    type View = CreditLineView;
}
