use super::view::ResolvePageView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct ResolvePageModel {
    pub entry: Option<String>,
}

impl From<&ResolvePageView> for ResolvePageModel {
    fn from(view: &ResolvePageView) -> Self {
        let ResolvePageView { entry } = view.clone();
        Self { entry }
    }
}

impl Layer for ResolvePageModel {
    type Layer = PresentationLayer;
}

impl Model for ResolvePageModel {
    type View = ResolvePageView;
}
