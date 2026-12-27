use super::view::FooterLinkIconView;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct FooterLinkIconModel {
    pub icon: Option<&'static str>,
}

impl From<&FooterLinkIconView> for FooterLinkIconModel {
    fn from(view: &FooterLinkIconView) -> Self {
        let FooterLinkIconView { icon } = view.clone();
        Self { icon }
    }
}

impl Layer for FooterLinkIconModel {
    type Layer = PresentationLayer;
}

impl Model for FooterLinkIconModel {
    type View = FooterLinkIconView;
}
