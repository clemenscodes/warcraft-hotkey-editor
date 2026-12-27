use super::view::InfoContentView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct InfoContentModel {
    pub intro: &'static str,
    pub warning: Option<&'static str>,
}

impl From<&InfoContentView> for InfoContentModel {
    fn from(view: &InfoContentView) -> Self {
        let InfoContentView { intro, warning } = view.clone();
        Self { intro, warning }
    }
}

impl Layer for InfoContentModel {
    type Layer = PresentationLayer;
}

impl Model for InfoContentModel {
    type View = InfoContentView;
}
