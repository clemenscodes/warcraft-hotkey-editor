use super::view::ConflictDetailUnitIconView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;
#[derive(Clone, PartialEq)]
pub struct ConflictDetailUnitIconModel {
    pub source: Option<String>,
    pub alternative: String,
}

impl From<&ConflictDetailUnitIconView> for ConflictDetailUnitIconModel {
    fn from(view: &ConflictDetailUnitIconView) -> Self {
        let ConflictDetailUnitIconView {
            source,
            alternative,
        } = view.clone();
        Self {
            source,
            alternative,
        }
    }
}

impl Layer for ConflictDetailUnitIconModel {
    type Layer = PresentationLayer;
}

impl Model for ConflictDetailUnitIconModel {
    type View = ConflictDetailUnitIconView;
}
