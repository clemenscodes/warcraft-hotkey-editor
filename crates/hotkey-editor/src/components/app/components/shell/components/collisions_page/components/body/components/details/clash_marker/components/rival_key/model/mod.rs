use super::view::RivalKeyView;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;
#[derive(Props, Clone, PartialEq)]
pub struct RivalKeyModel {
    #[props(into)]
    pub text: String,
}

impl From<&RivalKeyView> for RivalKeyModel {
    fn from(view: &RivalKeyView) -> Self {
        let RivalKeyView { text } = view.clone();
        Self { text }
    }
}

impl Layer for RivalKeyModel {
    type Layer = PresentationLayer;
}

impl Model for RivalKeyModel {
    type View = RivalKeyView;
}
