use super::view::FightNameButtonView;
use dioxus::prelude::{EventHandler, MouseEvent};
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;
use hotkey_editor_application::identity::ObjectIdentity;

#[derive(Clone, PartialEq)]
pub struct FightNameButtonModel {
    pub name: String,
    pub object_identity: ObjectIdentity,
    pub has_unit: bool,
    pub click_handler: EventHandler<MouseEvent>,
}

impl From<&FightNameButtonView> for FightNameButtonModel {
    fn from(view: &FightNameButtonView) -> Self {
        let FightNameButtonView {
            name,
            object_identity,
            has_unit,
            click_handler,
        } = view.clone();
        Self {
            name,
            object_identity,
            has_unit,
            click_handler,
        }
    }
}

impl Layer for FightNameButtonModel {
    type Layer = PresentationLayer;
}

impl Model for FightNameButtonModel {
    type View = FightNameButtonView;
}
