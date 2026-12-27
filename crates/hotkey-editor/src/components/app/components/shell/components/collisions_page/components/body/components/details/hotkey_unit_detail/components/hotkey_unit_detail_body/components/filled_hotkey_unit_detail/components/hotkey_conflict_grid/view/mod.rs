use crate::components::app::components::shell::components::collisions_page::presentation::HotkeyConflictView;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;
use warcraft_api::WarcraftObjectId;

#[derive(Clone, PartialEq)]
pub struct HotkeyConflictGridView {
    pub conflicts: Vec<HotkeyConflictView>,
    pub unit_id: WarcraftObjectId,
}

impl Layer for HotkeyConflictGridView {
    type Layer = PresentationLayer;
}

impl View for HotkeyConflictGridView {}
