use crate::components::app::components::shell::components::collisions_page::presentation::HotkeyConflictView;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::view::View;
use warcraft_api::WarcraftObjectId;

#[derive(Clone, PartialEq)]
pub struct HotkeyConflictCardView {
    pub conflict: HotkeyConflictView,
    pub unit_id: WarcraftObjectId,
}

impl Layer for HotkeyConflictCardView {
    type Layer = PresentationLayer;
}

impl View for HotkeyConflictCardView {}
