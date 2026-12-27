use super::view::StatIconImgView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct StatIconImgModel {
    pub src: Asset,
    #[props(into)]
    pub alt: String,
}

impl From<&StatIconImgView> for StatIconImgModel {
    fn from(view: &StatIconImgView) -> Self {
        let StatIconImgView { src, alt } = view.clone();
        Self { src, alt }
    }
}

impl Layer for StatIconImgModel {
    type Layer = PresentationLayer;
}

impl Model for StatIconImgModel {
    type View = StatIconImgView;
}
