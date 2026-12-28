use super::view::FightNamePlateView;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;
use warcraft_core_identity::ObjectIdentity;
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
