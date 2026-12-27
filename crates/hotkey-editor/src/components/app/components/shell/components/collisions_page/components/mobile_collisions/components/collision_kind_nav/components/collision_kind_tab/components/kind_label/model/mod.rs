use super::view::KindLabelView;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct KindLabelModel {
    #[props(into)]
    pub text: String,
}

impl From<&KindLabelView> for KindLabelModel {
    fn from(view: &KindLabelView) -> Self {
        let KindLabelView { text } = view.clone();
        Self { text }
    }
}

impl Layer for KindLabelModel {
    type Layer = PresentationLayer;
}

impl Model for KindLabelModel {
    type View = KindLabelView;
}
