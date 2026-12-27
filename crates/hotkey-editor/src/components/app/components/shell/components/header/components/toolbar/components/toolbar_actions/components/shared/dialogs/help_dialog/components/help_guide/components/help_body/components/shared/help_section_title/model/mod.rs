use super::view::HelpSectionTitleView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct HelpSectionTitleModel {
    #[props(into)]
    pub title: String,
}

impl From<&HelpSectionTitleView> for HelpSectionTitleModel {
    fn from(view: &HelpSectionTitleView) -> Self {
        let HelpSectionTitleView { title } = view.clone();
        Self { title }
    }
}

impl Layer for HelpSectionTitleModel {
    type Layer = PresentationLayer;
}

impl Model for HelpSectionTitleModel {
    type View = HelpSectionTitleView;
}
