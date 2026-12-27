use super::view::CardSummaryView;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;
use warcraft_core_identity::ObjectIdentity;

#[derive(Props, Clone, PartialEq)]
pub struct CardSummaryModel {
    #[props(into)]
    pub display_name: String,
    pub unit_id: ObjectIdentity,
    pub selection_state: bool,
}

impl From<&CardSummaryView> for CardSummaryModel {
    fn from(view: &CardSummaryView) -> Self {
        let CardSummaryView {
            display_name,
            unit_id,
            selection_state,
        } = view.clone();
        Self {
            display_name,
            unit_id,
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
