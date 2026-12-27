use super::view::SourceLinkView;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct SourceLinkModel {
    pub label: &'static str,
    pub href: &'static str,
    pub icon: Option<&'static str>,
}

impl From<&SourceLinkView> for SourceLinkModel {
    fn from(view: &SourceLinkView) -> Self {
        let SourceLinkView { label, href, icon } = view.clone();
        Self { label, href, icon }
    }
}

impl Layer for SourceLinkModel {
    type Layer = PresentationLayer;
}

impl Model for SourceLinkModel {
    type View = SourceLinkView;
}
