use crate::components::app::components::shell::components::editor_page::components::editor_workspace::components::race_theme::components::unit_detail::presentation::UnitCommandGridSlots;
use crate::services::customkeys::queries::unit_override_target_query::UnitOverrideTargetView;
use stack_domain_driven_design_core::view::View;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::layer::Layer;

#[derive(Clone, PartialEq)]
pub struct UnitDetailBodyView {
    pub(crate) grid_slots: UnitCommandGridSlots,
    pub(crate) override_target: UnitOverrideTargetView,
}

impl Layer for UnitDetailBodyView {
    type Layer = PresentationLayer;
}

impl View for UnitDetailBodyView {}
