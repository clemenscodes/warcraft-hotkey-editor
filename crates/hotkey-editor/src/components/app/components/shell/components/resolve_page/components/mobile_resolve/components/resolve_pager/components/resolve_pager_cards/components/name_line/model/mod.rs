use super::view::NameLineView;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;
#[derive(Props, Clone, PartialEq)]
pub struct NameLineModel {
    #[props(into)]
    pub text: String,
    pub is_link: bool,
}

impl From<&NameLineView> for NameLineModel {
    fn from(view: &NameLineView) -> Self {
        let NameLineView { text, is_link } = view.clone();
        Self { text, is_link }
    }
}

impl Layer for NameLineModel {
    type Layer = PresentationLayer;
}

impl Model for NameLineModel {
    type View = NameLineView;
}
