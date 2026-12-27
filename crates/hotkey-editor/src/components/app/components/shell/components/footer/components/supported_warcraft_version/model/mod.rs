use super::view::SupportedWarcraftVersionView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;
use warcraft_api::WarcraftVersion;

#[derive(Props, Clone, PartialEq)]
pub struct SupportedWarcraftVersionModel {
    pub label: &'static str,
    pub version: WarcraftVersion,
}

impl From<&SupportedWarcraftVersionView> for SupportedWarcraftVersionModel {
    fn from(view: &SupportedWarcraftVersionView) -> Self {
        let SupportedWarcraftVersionView { label, version } = view.clone();
        Self { label, version }
    }
}

impl Layer for SupportedWarcraftVersionModel {
    type Layer = PresentationLayer;
}

impl Model for SupportedWarcraftVersionModel {
    type View = SupportedWarcraftVersionView;
}
