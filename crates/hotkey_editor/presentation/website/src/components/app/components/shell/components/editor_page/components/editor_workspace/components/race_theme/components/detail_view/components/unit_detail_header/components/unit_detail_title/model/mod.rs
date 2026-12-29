use super::view::UnitDetailTitleView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;
use hotkey_editor_application::identity::ObjectIdentity;

#[derive(Clone, PartialEq)]
pub struct UnitDetailTitleModel {
    pub unit_name: String,
    pub unit_identity: ObjectIdentity,
    pub has_hero_attributes: bool,
}

impl From<&UnitDetailTitleView> for UnitDetailTitleModel {
    fn from(view: &UnitDetailTitleView) -> Self {
        let UnitDetailTitleView {
            unit_name,
            unit_identity,
            has_hero_attributes,
        } = view.clone();
        Self {
            unit_name,
            unit_identity,
            has_hero_attributes,
        }
    }
}

impl Layer for UnitDetailTitleModel {
    type Layer = PresentationLayer;
}

impl Model for UnitDetailTitleModel {
    type View = UnitDetailTitleView;
}
