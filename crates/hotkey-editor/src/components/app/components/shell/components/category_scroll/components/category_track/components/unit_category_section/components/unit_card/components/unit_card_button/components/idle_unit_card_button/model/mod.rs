use super::view::IdleUnitCardButtonView;
use crate::components::app::components::shell::components::icons::IconUrl;
use dioxus::prelude::{EventHandler, KeyboardEvent, MouseEvent, Props};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;
use warcraft_core_identity::ObjectIdentity;

#[derive(Props, Clone, PartialEq)]
pub struct IdleUnitCardButtonModel {
    pub icon_path: Option<IconUrl>,
    #[props(into)]
    pub display_name: String,
    pub unit_id: ObjectIdentity,
    pub onclick: EventHandler<MouseEvent>,
    pub onkeydown: EventHandler<KeyboardEvent>,
}

impl From<&IdleUnitCardButtonView> for IdleUnitCardButtonModel {
    fn from(view: &IdleUnitCardButtonView) -> Self {
        let IdleUnitCardButtonView {
            icon_path,
            display_name,
            unit_id,
            onclick,
            onkeydown,
        } = view.clone();
        Self {
            icon_path,
            display_name,
            unit_id,
            onclick,
            onkeydown,
        }
    }
}

impl Layer for IdleUnitCardButtonModel {
    type Layer = PresentationLayer;
}

impl Model for IdleUnitCardButtonModel {
    type View = IdleUnitCardButtonView;
}
