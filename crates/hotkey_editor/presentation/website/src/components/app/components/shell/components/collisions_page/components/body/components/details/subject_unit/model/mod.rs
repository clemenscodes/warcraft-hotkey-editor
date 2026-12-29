use super::view::SubjectUnitView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;
use hotkey_editor_application::identity::ObjectIdentity;
#[derive(Clone, PartialEq)]
pub struct SubjectUnitModel {
    pub unit_identity: ObjectIdentity,
    pub icon_address: Option<String>,
    pub name: String,
}

impl From<&SubjectUnitView> for SubjectUnitModel {
    fn from(view: &SubjectUnitView) -> Self {
        let SubjectUnitView {
            unit_identity,
            icon_address,
            name,
        } = view.clone();
        Self {
            unit_identity,
            icon_address,
            name,
        }
    }
}

impl Layer for SubjectUnitModel {
    type Layer = PresentationLayer;
}

impl Model for SubjectUnitModel {
    type View = SubjectUnitView;
}
