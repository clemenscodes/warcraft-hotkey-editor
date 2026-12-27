use super::view::DetailBodyView;
use crate::components::app::components::shell::components::editor_page::components::editor_workspace::components::race_theme::components::detail_view::presentation::UnitCommandGridSlots;
use hotkey_editor_application::custom_keys::query::override_target::OverrideTargetView;
use dioxus::prelude::{Props};
use domain_driven_design_core::model::Model;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::layer::Layer;

#[derive(Props, Clone, PartialEq)]
pub struct DetailBodyModel {
    pub(crate) grid_slots: UnitCommandGridSlots,
    pub(crate) override_target: OverrideTargetView,
}

impl From<&DetailBodyView> for DetailBodyModel {
    fn from(view: &DetailBodyView) -> Self {
        let DetailBodyView {
            grid_slots,
            override_target,
        } = view.clone();
        Self {
            grid_slots,
            override_target,
        }
    }
}

impl Layer for DetailBodyModel {
    type Layer = PresentationLayer;
}

impl Model for DetailBodyModel {
    type View = DetailBodyView;
}
