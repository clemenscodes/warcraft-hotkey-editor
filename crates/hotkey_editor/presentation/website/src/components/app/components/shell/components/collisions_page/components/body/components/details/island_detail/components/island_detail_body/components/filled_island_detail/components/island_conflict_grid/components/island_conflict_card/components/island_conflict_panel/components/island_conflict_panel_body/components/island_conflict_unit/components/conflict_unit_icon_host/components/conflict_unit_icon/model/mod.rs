use super::view::ConflictUnitIconView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;
#[derive(Clone, PartialEq)]
pub struct ConflictUnitIconModel {
    pub source: Option<String>,
    pub alternative: String,
}

impl From<&ConflictUnitIconView> for ConflictUnitIconModel {
    fn from(view: &ConflictUnitIconView) -> Self {
        let ConflictUnitIconView {
            source,
            alternative,
        } = view.clone();
        Self {
            source,
            alternative,
        }
    }
}

impl Layer for ConflictUnitIconModel {
    type Layer = PresentationLayer;
}

impl Model for ConflictUnitIconModel {
    type View = ConflictUnitIconView;
}
