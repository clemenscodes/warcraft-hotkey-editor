use super::view::StatLabelView;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct StatLabelModel {
    #[props(into)]
    pub text: String,
}

impl From<&StatLabelView> for StatLabelModel {
    fn from(view: &StatLabelView) -> Self {
        let StatLabelView { text } = view.clone();
        Self { text }
    }
}

impl Layer for StatLabelModel {
    type Layer = PresentationLayer;
}

impl Model for StatLabelModel {
    type View = StatLabelView;
}
