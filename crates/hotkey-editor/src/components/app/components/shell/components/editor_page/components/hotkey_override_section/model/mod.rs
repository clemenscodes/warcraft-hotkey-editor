use super::view::HotkeyOverrideSectionView;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;
use hotkey_editor_application::custom_keys::query::override_target::OverrideTargetView;

#[derive(Props, Clone, PartialEq)]
pub struct HotkeyOverrideSectionModel {
    pub(crate) override_target: OverrideTargetView,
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
