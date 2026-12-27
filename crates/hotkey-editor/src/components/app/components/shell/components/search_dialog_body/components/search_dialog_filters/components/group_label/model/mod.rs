use super::view::GroupLabelView;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct GroupLabelModel {
    pub label: &'static str,
}

impl From<&GroupLabelView> for GroupLabelModel {
    fn from(view: &GroupLabelView) -> Self {
        let GroupLabelView { label } = view.clone();
        Self { label }
    }
}

impl Layer for GroupLabelModel {
    type Layer = PresentationLayer;
}

impl Model for GroupLabelModel {
    type View = GroupLabelView;
}
