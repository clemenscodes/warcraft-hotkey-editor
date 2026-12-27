use crate::services::customkeys::queries::unit_override_target_query::UnitOverrideTargetView;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::view::View;

#[derive(Clone, PartialEq)]
pub struct HotkeyOverrideSectionView {
    pub(crate) override_target: UnitOverrideTargetView,
}

impl Layer for HotkeyOverrideSectionView {
    type Layer = PresentationLayer;
}

impl View for HotkeyOverrideSectionView {}
