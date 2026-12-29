use super::view::PlanSummaryView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct PlanSummaryModel {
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
