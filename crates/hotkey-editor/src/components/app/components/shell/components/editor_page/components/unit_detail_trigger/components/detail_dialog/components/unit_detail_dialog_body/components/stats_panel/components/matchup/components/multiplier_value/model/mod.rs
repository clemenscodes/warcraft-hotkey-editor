use super::view::MultiplierValueView;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct MultiplierValueModel {
    pub multiplier: f32,
}

impl From<&MultiplierValueView> for MultiplierValueModel {
    fn from(view: &MultiplierValueView) -> Self {
        let MultiplierValueView { multiplier } = view.clone();
        Self { multiplier }
    }
}

impl Layer for MultiplierValueModel {
    type Layer = PresentationLayer;
}

impl Model for MultiplierValueModel {
    type View = MultiplierValueView;
}
