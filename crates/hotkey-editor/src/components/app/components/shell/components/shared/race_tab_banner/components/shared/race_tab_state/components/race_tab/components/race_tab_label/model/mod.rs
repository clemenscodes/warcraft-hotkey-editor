use super::view::RaceTabLabelView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct RaceTabLabelModel {
    pub label: String,
}

impl From<&RaceTabLabelView> for RaceTabLabelModel {
    fn from(view: &RaceTabLabelView) -> Self {
        let RaceTabLabelView { label } = view.clone();
        Self { label }
    }
}

impl Layer for RaceTabLabelModel {
    type Layer = PresentationLayer;
}

impl Model for RaceTabLabelModel {
    type View = RaceTabLabelView;
}
