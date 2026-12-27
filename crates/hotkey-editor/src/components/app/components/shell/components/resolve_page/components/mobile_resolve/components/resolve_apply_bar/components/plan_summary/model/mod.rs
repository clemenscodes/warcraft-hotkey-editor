use super::view::PlanSummaryView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct PlanSummaryModel {
    #[props(into)]
    pub moves_text: String,
    pub unresolved_count: usize,
}

impl From<&PlanSummaryView> for PlanSummaryModel {
    fn from(view: &PlanSummaryView) -> Self {
        let PlanSummaryView {
            moves_text,
            unresolved_count,
        } = view.clone();
        Self {
            moves_text,
            unresolved_count,
        }
    }
}

impl Layer for PlanSummaryModel {
    type Layer = PresentationLayer;
}

impl Model for PlanSummaryModel {
    type View = PlanSummaryView;
}
