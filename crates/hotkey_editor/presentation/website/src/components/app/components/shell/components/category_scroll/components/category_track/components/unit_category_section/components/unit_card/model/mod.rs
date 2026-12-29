use super::view::UnitCardView;
use crate::components::app::components::shell::components::icons::IconAddress;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;
use hotkey_editor_application::identity::ObjectIdentity;
use hotkey_editor_application::unit::UnitKind;

#[derive(Clone, PartialEq)]
pub struct UnitCardModel {
    pub unit_identity: ObjectIdentity,
    pub display_name: String,
    pub icon_path: Option<IconAddress>,
    pub unit_kind: UnitKind,
}

impl From<&UnitCardView> for UnitCardModel {
    fn from(view: &UnitCardView) -> Self {
        let UnitCardView {
            unit_identity,
            display_name,
            icon_path,
            unit_kind,
        } = view.clone();
        Self {
            unit_identity,
            display_name,
            icon_path,
            unit_kind,
        }
    }
}

impl Layer for UnitCardModel {
    type Layer = PresentationLayer;
}

impl Model for UnitCardModel {
    type View = UnitCardView;
}
