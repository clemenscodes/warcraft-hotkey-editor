use super::view::GhostBadgeView;
use dioxus::prelude::Props;
use keybind_core_hotkey::HotkeyToken;

use crate::components::app::components::shell::components::editor_page::components::editor_workspace::components::race_theme::components::detail_view::components::detail_body::components::unit_detail_row::components::grid_editors::grid_editor::components::hotkey_badge::HotkeyBadgeState;
use domain_driven_design_core::model::Model;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::layer::Layer;

#[derive(Props, Clone, PartialEq)]
pub struct GhostBadgeModel {
    pub letter: HotkeyToken,
    pub state: HotkeyBadgeState,
}

impl From<&GhostBadgeView> for GhostBadgeModel {
    fn from(view: &GhostBadgeView) -> Self {
        let GhostBadgeView { letter, state } = view.clone();
        Self { letter, state }
    }
}

impl Layer for GhostBadgeModel {
    type Layer = PresentationLayer;
}

impl Model for GhostBadgeModel {
    type View = GhostBadgeView;
}
