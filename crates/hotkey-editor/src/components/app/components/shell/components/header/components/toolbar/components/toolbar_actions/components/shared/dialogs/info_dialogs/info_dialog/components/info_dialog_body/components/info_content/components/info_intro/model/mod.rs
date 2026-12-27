use super::view::InfoIntroView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct InfoIntroModel {
    pub intro: &'static str,
}

impl From<&InfoIntroView> for InfoIntroModel {
    fn from(view: &InfoIntroView) -> Self {
        let InfoIntroView { intro } = view.clone();
        Self { intro }
    }
}

impl Layer for InfoIntroModel {
    type Layer = PresentationLayer;
}

impl Model for InfoIntroModel {
    type View = InfoIntroView;
}
