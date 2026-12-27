use super::view::PlanUnresolvedView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;
#[derive(Props, Clone, PartialEq)]
pub struct PlanUnresolvedModel {
    pub count: usize,
}

impl From<&PlanUnresolvedView> for PlanUnresolvedModel {
    fn from(view: &PlanUnresolvedView) -> Self {
        let PlanUnresolvedView { count } = view.clone();
        Self { count }
    }
}

impl Layer for PlanUnresolvedModel {
    type Layer = PresentationLayer;
}

impl Model for PlanUnresolvedModel {
    type View = PlanUnresolvedView;
}
