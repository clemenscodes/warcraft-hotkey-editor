use super::view::UnitCardButtonView;
use crate::components::app::components::shell::components::icons::IconUrl;
use dioxus::prelude::{EventHandler, KeyboardEvent, MouseEvent, Props};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;
use warcraft_core_identity::ObjectIdentity;

#[derive(Props, Clone, PartialEq)]
pub struct UnitCardButtonModel {
    pub icon_path: Option<IconUrl>,
    #[props(into)]
    pub display_name: String,
    pub unit_id: ObjectIdentity,
    pub selection_state: bool,
    pub onclick: EventHandler<MouseEvent>,
    pub onkeydown: EventHandler<KeyboardEvent>,
}

impl From<&UnitCardButtonView> for UnitCardButtonModel {
    fn from(view: &UnitCardButtonView) -> Self {
        let UnitCardButtonView {
            icon_path,
            display_name,
            unit_id,
            selection_state,
            onclick,
            onkeydown,
        } = view.clone();
        Self {
            icon_path,
            display_name,
            unit_id,
            selection_state,
            onclick,
            onkeydown,
        }
    }
}

impl Layer for UnitCardButtonModel {
    type Layer = PresentationLayer;
}

impl Model for UnitCardButtonModel {
    type View = UnitCardButtonView;
}
