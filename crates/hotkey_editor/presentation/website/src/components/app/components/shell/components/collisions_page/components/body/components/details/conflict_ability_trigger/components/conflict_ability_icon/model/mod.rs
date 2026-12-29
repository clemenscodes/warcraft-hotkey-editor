use super::view::ConflictAbilityIconView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;
#[derive(Clone, PartialEq)]
pub struct ConflictAbilityIconModel {
    pub source: Option<String>,
    pub alternative: String,
}

impl From<&ConflictAbilityIconView> for ConflictAbilityIconModel {
    fn from(view: &ConflictAbilityIconView) -> Self {
        let ConflictAbilityIconView {
            source,
            alternative,
        } = view.clone();
        Self {
            source,
            alternative,
        }
    }
}

impl Layer for ConflictAbilityIconModel {
    type Layer = PresentationLayer;
}

impl Model for ConflictAbilityIconModel {
    type View = ConflictAbilityIconView;
}
