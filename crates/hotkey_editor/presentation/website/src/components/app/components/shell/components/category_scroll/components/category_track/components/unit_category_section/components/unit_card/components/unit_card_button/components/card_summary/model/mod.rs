use super::view::CardSummaryView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;
use hotkey_editor_application::identity::ObjectIdentity;

#[derive(Clone, PartialEq)]
pub struct CardSummaryModel {
    pub display_name: String,
    pub unit_identity: ObjectIdentity,
    pub selection_state: bool,
}

impl From<&CardSummaryView> for CardSummaryModel {
    fn from(view: &CardSummaryView) -> Self {
        let CardSummaryView {
            display_name,
            unit_identity,
            selection_state,
        } = view.clone();
        Self {
            display_name,
            unit_identity,
            selection_state,
        }
    }
}

impl Layer for CardSummaryModel {
    type Layer = PresentationLayer;
}

impl Model for CardSummaryModel {
    type View = CardSummaryView;
}
