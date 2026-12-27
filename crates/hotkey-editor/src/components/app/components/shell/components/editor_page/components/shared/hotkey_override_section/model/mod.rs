use super::view::HotkeyOverrideSectionView;
use crate::services::customkeys::queries::unit_override_target_query::UnitOverrideTargetView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct HotkeyOverrideSectionModel {
    pub(crate) override_target: UnitOverrideTargetView,
}

impl From<&HotkeyOverrideSectionView> for HotkeyOverrideSectionModel {
    fn from(view: &HotkeyOverrideSectionView) -> Self {
        let HotkeyOverrideSectionView { override_target } = view.clone();
        Self { override_target }
    }
}

impl Layer for HotkeyOverrideSectionModel {
    type Layer = PresentationLayer;
}

impl Model for HotkeyOverrideSectionModel {
    type View = HotkeyOverrideSectionView;
}
