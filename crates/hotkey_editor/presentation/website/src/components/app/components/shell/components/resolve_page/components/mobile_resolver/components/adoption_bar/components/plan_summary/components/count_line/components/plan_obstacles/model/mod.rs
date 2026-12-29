use super::view::PlanUnresolvedView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;
#[derive(Clone, PartialEq)]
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
