use crate::components::app::components::shell::components::collisions_page::presentation::HotkeyUnitView;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::view::View;

#[derive(Clone, PartialEq)]
pub struct FilledHotkeyUnitDetailView {
    pub unit_view: HotkeyUnitView,
}

impl Layer for FilledHotkeyUnitDetailView {
    type Layer = PresentationLayer;
}

impl View for FilledHotkeyUnitDetailView {}
