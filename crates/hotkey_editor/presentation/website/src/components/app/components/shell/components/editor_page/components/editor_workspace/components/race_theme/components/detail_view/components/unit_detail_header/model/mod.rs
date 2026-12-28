use super::view::UnitDetailHeaderView;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;
use warcraft_core_identity::ObjectIdentity;

#[derive(Clone, PartialEq)]
pub struct UnitDetailHeaderModel {
    pub unit_name: String,
    pub unit_identity: ObjectIdentity,
    pub portrait_address: Option<String>,
    pub has_hero_attributes: bool,
}

impl From<&UnitDetailHeaderView> for UnitDetailHeaderModel {
    fn from(view: &UnitDetailHeaderView) -> Self {
        let UnitDetailHeaderView {
            unit_name,
            unit_identity,
            portrait_address,
            has_hero_attributes,
        } = view.clone();
        Self {
            unit_name,
            unit_identity,
            portrait_address,
            has_hero_attributes,
        }
    }
}

impl Layer for UnitDetailHeaderModel {
    type Layer = PresentationLayer;
}

impl Model for UnitDetailHeaderModel {
    type View = UnitDetailHeaderView;
}
