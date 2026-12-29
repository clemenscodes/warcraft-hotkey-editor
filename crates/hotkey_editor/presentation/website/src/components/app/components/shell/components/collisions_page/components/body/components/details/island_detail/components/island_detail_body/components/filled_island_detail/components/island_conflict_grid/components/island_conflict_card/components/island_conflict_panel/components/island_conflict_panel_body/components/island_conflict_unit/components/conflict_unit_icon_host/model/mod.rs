use super::view::ConflictUnitIconHostView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;
#[derive(Clone, PartialEq)]
pub struct ConflictUnitIconHostModel {
    pub source: Option<String>,
    pub alternative: String,
}

impl From<&ConflictUnitIconHostView> for ConflictUnitIconHostModel {
    fn from(view: &ConflictUnitIconHostView) -> Self {
        let ConflictUnitIconHostView {
            source,
            alternative,
        } = view.clone();
        Self {
            source,
            alternative,
        }
    }
}

impl Layer for ConflictUnitIconHostModel {
    type Layer = PresentationLayer;
}

impl Model for ConflictUnitIconHostModel {
    type View = ConflictUnitIconHostView;
}
