use super::view::UnitCardView;
use crate::components::app::components::shell::components::icons::IconUrl;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;
use warcraft_core_identity::ObjectIdentity;
use warcraft_core_unit::UnitKind;

#[derive(Props, Clone, PartialEq)]
pub struct UnitCardModel {
    pub unit_id: ObjectIdentity,
    pub display_name: String,
    pub icon_path: Option<IconUrl>,
    pub unit_kind: UnitKind,
}

impl From<&UnitCardView> for UnitCardModel {
    fn from(view: &UnitCardView) -> Self {
        let UnitCardView {
            unit_id,
            display_name,
            icon_path,
            unit_kind,
        } = view.clone();
        Self {
            unit_id,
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
