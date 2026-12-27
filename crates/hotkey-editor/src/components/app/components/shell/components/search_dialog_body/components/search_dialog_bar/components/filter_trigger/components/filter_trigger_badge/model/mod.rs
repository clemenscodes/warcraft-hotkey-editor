use super::view::FilterTriggerBadgeView;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct FilterTriggerBadgeModel {
    pub count: usize,
}

impl From<&FilterTriggerBadgeView> for FilterTriggerBadgeModel {
    fn from(view: &FilterTriggerBadgeView) -> Self {
        let FilterTriggerBadgeView { count } = view.clone();
        Self { count }
    }
}

impl Layer for FilterTriggerBadgeModel {
    type Layer = PresentationLayer;
}

impl Model for FilterTriggerBadgeModel {
    type View = FilterTriggerBadgeView;
}
