use super::view::TileBadgeView;
use crate::components::app::components::shell::components::editor_page::components::editor_workspace::components::race_theme::components::unit_detail::components::unit_detail_body::components::unit_detail_row::components::shared::grid_editors::shared::grid_editor::components::shared::hotkey_badge::HotkeyBadgeState;
use dioxus::prelude::*;
use warcraft_keybinds::HotkeyToken;
use stack_domain_driven_design_core::model::Model;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::layer::Layer;

#[derive(Props, Clone, PartialEq)]
pub struct TileBadgeModel {
    pub letter: HotkeyToken,
    pub state: HotkeyBadgeState,
}

impl From<&TileBadgeView> for TileBadgeModel {
    fn from(view: &TileBadgeView) -> Self {
        let TileBadgeView { letter, state } = view.clone();
        Self { letter, state }
    }
}

impl Layer for TileBadgeModel {
    type Layer = PresentationLayer;
}

impl Model for TileBadgeModel {
    type View = TileBadgeView;
}
