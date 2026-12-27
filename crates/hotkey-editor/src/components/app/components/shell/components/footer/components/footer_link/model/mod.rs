use super::view::FooterLinkView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct FooterLinkModel {
    pub label: &'static str,
    pub href: &'static str,
    pub icon: Option<&'static str>,
}

impl From<&FooterLinkView> for FooterLinkModel {
    fn from(view: &FooterLinkView) -> Self {
        let FooterLinkView { label, href, icon } = view.clone();
        Self { label, href, icon }
    }
}

impl Layer for FooterLinkModel {
    type Layer = PresentationLayer;
}

impl Model for FooterLinkModel {
    type View = FooterLinkView;
}
