use super::view::FilterGroupLabelView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct FilterGroupLabelModel {
    pub label: &'static str,
}

impl From<&FilterGroupLabelView> for FilterGroupLabelModel {
    fn from(view: &FilterGroupLabelView) -> Self {
        let FilterGroupLabelView { label } = view.clone();
        Self { label }
    }
}

impl Layer for FilterGroupLabelModel {
    type Layer = PresentationLayer;
}

impl Model for FilterGroupLabelModel {
    type View = FilterGroupLabelView;
}
