use dioxus::prelude::Props;
use crate::components::app::components::shell::components::editor_page::components::editor_workspace::components::race_theme::components::detail_view::components::detail_body::components::unit_detail_row::components::grid_editors::grid_editor::components::hotkey_badge::HotkeyBadgeState;
use hotkey_editor_application::hotkey::HotkeyToken;
use domain_driven_design_application::view::View;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::layer::Layer;

#[derive(Props, Clone, PartialEq)]
pub struct TileBadgeView {
    pub letter: HotkeyToken,
    pub state: HotkeyBadgeState,
}

impl Layer for TileBadgeView {
    type Layer = PresentationLayer;
}

impl View for TileBadgeView {}
