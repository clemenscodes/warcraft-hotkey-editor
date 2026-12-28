use super::view::UnitCardView;
use crate::components::app::components::shell::components::icons::IconAddress;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;
use warcraft_core_identity::ObjectIdentity;
use warcraft_core_unit::UnitKind;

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
