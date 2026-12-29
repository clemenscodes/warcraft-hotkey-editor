use super::view::CauseBadgeView;
use crate::components::app::components::shell::components::resolve_page::presentation::ReasonKind;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct CauseBadgeModel {
    pub kind: ReasonKind,
    pub label: String,
}

impl From<&CauseBadgeView> for CauseBadgeModel {
    fn from(view: &CauseBadgeView) -> Self {
        let CauseBadgeView { kind, label } = view.clone();
        Self { kind, label }
    }
}

impl Layer for CauseBadgeModel {
    type Layer = PresentationLayer;
}

impl Model for CauseBadgeModel {
    type View = CauseBadgeView;
}
