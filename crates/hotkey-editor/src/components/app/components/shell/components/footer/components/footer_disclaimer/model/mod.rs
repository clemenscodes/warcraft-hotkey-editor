use super::view::FooterDisclaimerView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct FooterDisclaimerModel {
    pub text: &'static str,
}

impl From<&FooterDisclaimerView> for FooterDisclaimerModel {
    fn from(view: &FooterDisclaimerView) -> Self {
        let FooterDisclaimerView { text } = view.clone();
        Self { text }
    }
}

impl Layer for FooterDisclaimerModel {
    type Layer = PresentationLayer;
}

impl Model for FooterDisclaimerModel {
    type View = FooterDisclaimerView;
}
