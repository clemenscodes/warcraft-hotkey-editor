use super::view::FightNameButtonView;
use dioxus::prelude::{EventHandler, MouseEvent, Props};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;
use warcraft_core_identity::ObjectIdentity;

#[derive(Props, Clone, PartialEq)]
pub struct FightNameButtonModel {
    #[props(into)]
    pub name: String,
    pub object_id: ObjectIdentity,
    pub has_unit: bool,
    pub onclick: EventHandler<MouseEvent>,
}

impl From<&FightNameButtonView> for FightNameButtonModel {
    fn from(view: &FightNameButtonView) -> Self {
        let FightNameButtonView {
            name,
            object_id,
            has_unit,
            onclick,
        } = view.clone();
        Self {
            name,
            object_id,
            has_unit,
            onclick,
        }
    }
}

impl Layer for FightNameButtonModel {
    type Layer = PresentationLayer;
}

impl Model for FightNameButtonModel {
    type View = FightNameButtonView;
}
