use dioxus::prelude::Props;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;
use hotkey_editor_application::custom_keys::query::override_target::OverrideTarget;

#[derive(Props, Clone, PartialEq)]
pub struct HotkeyOverrideSectionView {
    pub(crate) override_target: OverrideTarget,
}

impl Layer for HotkeyOverrideSectionView {
    type Layer = PresentationLayer;
}

impl View for HotkeyOverrideSectionView {}
