use super::view::PlainIconView;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct PlainIconModel {
    pub source: Option<String>,
    #[props(into)]
    pub alt: String,
}

impl From<&PlainIconView> for PlainIconModel {
    fn from(view: &PlainIconView) -> Self {
        let PlainIconView { source, alt } = view.clone();
        Self { source, alt }
    }
}

impl Layer for PlainIconModel {
    type Layer = PresentationLayer;
}

impl Model for PlainIconModel {
    type View = PlainIconView;
}
