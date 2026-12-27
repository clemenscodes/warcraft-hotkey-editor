use super::view::FooterCreditView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct FooterCreditModel {
    pub lead: &'static str,
    pub tail: &'static str,
    pub heart: &'static str,
}

impl From<&FooterCreditView> for FooterCreditModel {
    fn from(view: &FooterCreditView) -> Self {
        let FooterCreditView { lead, tail, heart } = view.clone();
        Self { lead, tail, heart }
    }
}

impl Layer for FooterCreditModel {
    type Layer = PresentationLayer;
}

impl Model for FooterCreditModel {
    type View = FooterCreditView;
}
