use super::view::SelectionBadgeView;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct SelectionBadgeModel {
    pub count: usize,
}

impl From<&SelectionBadgeView> for SelectionBadgeModel {
    fn from(view: &SelectionBadgeView) -> Self {
        let SelectionBadgeView { count } = view.clone();
        Self { count }
    }
}

impl Layer for SelectionBadgeModel {
    type Layer = PresentationLayer;
}

impl Model for SelectionBadgeModel {
    type View = SelectionBadgeView;
}
