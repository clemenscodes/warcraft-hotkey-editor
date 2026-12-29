use super::view::UnitDetailRowView;
use crate::components::app::components::shell::components::editor_page::components::editor_workspace::components::race_theme::components::detail_view::presentation::UnitCommandGridSlots;
use hotkey_editor_application::custom_keys::query::override_target::OverrideTarget;
use domain_driven_design_application::model::Model;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::layer::Layer;

#[derive(Clone, PartialEq)]
pub struct UnitDetailRowModel {
    pub(crate) grid_slots: UnitCommandGridSlots,
    pub(crate) override_target: OverrideTarget,
}

impl From<&UnitDetailRowView> for UnitDetailRowModel {
    fn from(view: &UnitDetailRowView) -> Self {
        let UnitDetailRowView {
            grid_slots,
            override_target,
        } = view.clone();
        Self {
            grid_slots,
            override_target,
        }
    }
}

impl Layer for UnitDetailRowModel {
    type Layer = PresentationLayer;
}

impl Model for UnitDetailRowModel {
    type View = UnitDetailRowView;
}
