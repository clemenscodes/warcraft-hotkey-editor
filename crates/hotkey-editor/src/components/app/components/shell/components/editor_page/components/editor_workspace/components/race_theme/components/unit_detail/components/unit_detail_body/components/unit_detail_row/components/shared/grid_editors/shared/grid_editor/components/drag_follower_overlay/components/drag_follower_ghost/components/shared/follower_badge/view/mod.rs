use warcraft_keybinds::HotkeyToken;
use crate::components::app::components::shell::components::editor_page::components::editor_workspace::components::race_theme::components::unit_detail::components::unit_detail_body::components::unit_detail_row::components::shared::grid_editors::shared::grid_editor::components::shared::hotkey_badge::HotkeyBadgeState;
use stack_domain_driven_design_core::view::View;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::layer::Layer;

#[derive(Clone, PartialEq)]
pub struct FollowerBadgeView {
    pub letter: HotkeyToken,
    pub state: HotkeyBadgeState,
}

impl Layer for FollowerBadgeView {
    type Layer = PresentationLayer;
}

impl View for FollowerBadgeView {}
