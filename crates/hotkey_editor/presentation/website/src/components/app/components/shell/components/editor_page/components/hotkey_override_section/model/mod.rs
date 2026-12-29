use super::view::HotkeyOverrideSectionView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;
use hotkey_editor_application::custom_keys::query::override_target::OverrideTarget;

#[derive(Clone, PartialEq)]
pub struct HotkeyOverrideSectionModel {
    pub(crate) override_target: OverrideTarget,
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
