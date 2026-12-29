use super::view::FightNamePlateView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;
use hotkey_editor_application::identity::ObjectIdentity;
#[derive(Clone, PartialEq)]
pub struct FightNamePlateModel {
    pub name: String,
    pub object_identity: ObjectIdentity,
}

impl From<&FightNamePlateView> for FightNamePlateModel {
    fn from(view: &FightNamePlateView) -> Self {
        let FightNamePlateView {
            name,
            object_identity,
        } = view.clone();
        Self {
            name,
            object_identity,
        }
    }
}

impl Layer for FightNamePlateModel {
    type Layer = PresentationLayer;
}

impl Model for FightNamePlateModel {
    type View = FightNamePlateView;
}
