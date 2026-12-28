use dioxus::prelude::Props;
use crate::components::app::components::shell::components::editor_page::components::editor_workspace::components::race_theme::components::detail_view::presentation::UnitCommandGridSlots;
use hotkey_editor_application::custom_keys::query::override_target::OverrideTargetView;
use domain_driven_design_core::view::View;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::layer::Layer;

#[derive(Props, Clone, PartialEq)]
pub struct UnitDetailRowView {
    pub(crate) grid_slots: UnitCommandGridSlots,
    pub(crate) override_target: OverrideTargetView,
}

impl Layer for UnitDetailRowView {
    type Layer = PresentationLayer;
}

impl View for UnitDetailRowView {}
