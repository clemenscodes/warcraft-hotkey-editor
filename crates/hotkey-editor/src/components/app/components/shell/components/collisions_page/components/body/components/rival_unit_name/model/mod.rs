use super::view::RivalUnitNameView;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;
#[derive(Props, Clone, PartialEq)]
pub struct RivalUnitNameModel {
    #[props(into)]
    pub text: String,
}

impl From<&RivalUnitNameView> for RivalUnitNameModel {
    fn from(view: &RivalUnitNameView) -> Self {
        let RivalUnitNameView { text } = view.clone();
        Self { text }
    }
}

impl Layer for RivalUnitNameModel {
    type Layer = PresentationLayer;
}

impl Model for RivalUnitNameModel {
    type View = RivalUnitNameView;
}
