use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;
use hotkey_editor_application::custom_keys::query::override_target::OverrideTargetView;

#[derive(Props, Clone, PartialEq)]
pub struct HotkeyOverrideSectionView {
    pub(crate) override_target: OverrideTargetView,
}

impl Layer for HotkeyOverrideSectionView {
    type Layer = PresentationLayer;
}

impl View for HotkeyOverrideSectionView {}
