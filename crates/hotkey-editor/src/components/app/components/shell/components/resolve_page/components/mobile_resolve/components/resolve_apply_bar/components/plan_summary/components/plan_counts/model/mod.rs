use super::view::PlanCountsView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;
#[derive(Props, Clone, PartialEq)]
pub struct PlanCountsModel {
    #[props(into)]
    pub moves_text: String,
    pub unresolved_count: usize,
}

impl From<&PlanCountsView> for PlanCountsModel {
    fn from(view: &PlanCountsView) -> Self {
        let PlanCountsView {
            moves_text,
            unresolved_count,
        } = view.clone();
        Self {
            moves_text,
            unresolved_count,
        }
    }
}

impl Layer for PlanCountsModel {
    type Layer = PresentationLayer;
}

impl Model for PlanCountsModel {
    type View = PlanCountsView;
}
