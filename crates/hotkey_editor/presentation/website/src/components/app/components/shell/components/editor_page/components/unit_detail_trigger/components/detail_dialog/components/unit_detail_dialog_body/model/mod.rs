use super::view::UnitDetailDialogBodyView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;
use hotkey_editor_application::identity::ObjectIdentity;

#[derive(Clone, PartialEq)]
pub struct UnitDetailDialogBodyModel {
    pub portrait_address: Option<String>,
    pub description_text: String,
    pub unit_identity: ObjectIdentity,
    pub has_hero_attributes: bool,
}

impl From<&UnitDetailDialogBodyView> for UnitDetailDialogBodyModel {
    fn from(view: &UnitDetailDialogBodyView) -> Self {
        let UnitDetailDialogBodyView {
            portrait_address,
            description_text,
            unit_identity,
            has_hero_attributes,
        } = view.clone();
        Self {
            portrait_address,
            description_text,
            unit_identity,
            has_hero_attributes,
        }
    }
}

impl Layer for UnitDetailDialogBodyModel {
    type Layer = PresentationLayer;
}

impl Model for UnitDetailDialogBodyModel {
    type View = UnitDetailDialogBodyView;
}
