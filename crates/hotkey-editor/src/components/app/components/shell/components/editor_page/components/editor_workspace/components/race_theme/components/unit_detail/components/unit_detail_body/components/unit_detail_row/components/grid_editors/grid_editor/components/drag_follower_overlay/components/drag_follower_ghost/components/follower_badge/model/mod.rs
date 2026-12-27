use super::view::FollowerBadgeView;
use dioxus::prelude::Props;
use warcraft_keybinds::HotkeyToken;

use crate::components::app::components::shell::components::editor_page::components::editor_workspace::components::race_theme::components::unit_detail::components::unit_detail_body::components::unit_detail_row::components::grid_editors::grid_editor::components::hotkey_badge::HotkeyBadgeState;
use domain_driven_design_core::model::Model;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::layer::Layer;

#[derive(Props, Clone, PartialEq)]
pub struct FollowerBadgeModel {
    pub letter: HotkeyToken,
    pub state: HotkeyBadgeState,
}

impl From<&FollowerBadgeView> for FollowerBadgeModel {
    fn from(view: &FollowerBadgeView) -> Self {
        let FollowerBadgeView { letter, state } = view.clone();
        Self { letter, state }
    }
}

impl Layer for FollowerBadgeModel {
    type Layer = PresentationLayer;
}

impl Model for FollowerBadgeModel {
    type View = FollowerBadgeView;
}
