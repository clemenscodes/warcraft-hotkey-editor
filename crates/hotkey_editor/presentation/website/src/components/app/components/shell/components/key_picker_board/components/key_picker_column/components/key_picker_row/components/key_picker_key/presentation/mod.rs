use super::model::KeyPickerKeyModel;
use crate::components::app::components::shell::components::key_picker_board::components::key_picker_column::components::key_picker_row::components::key_picker_key::components::color_key::ColorKeyState;
use crate::components::app::components::shell::components::key_picker_board::{
    KeyCellState, KeyWidth,
};
use crate::components::app::components::shell::components::tooltip::{
    TooltipAnchor, TooltipPosition,
};
use dioxus::prelude::{EventHandler, MouseEvent};
use domain_driven_design_application::presentation::Presentation;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::layer::Layer;

#[derive(Clone, Debug, PartialEq, Default)]
struct ConflictTooltip {
    text: String,
    tooltip_position: TooltipPosition,
    anchor: TooltipAnchor,
}

impl From<&KeyCellState> for ConflictTooltip {
    fn from(cell_state: &KeyCellState) -> Self {
        match cell_state {
            KeyCellState::Conflict {
                tooltip,
                tooltip_position,
                anchor,
            } => Self {
                text: tooltip.clone(),
                tooltip_position: *tooltip_position,
                anchor: *anchor,
            },
            _ => Self::default(),
        }
    }
}

pub(super) struct KeyPickerKeyPresentation {
    pub(super) state: ColorKeyState,
    pub(super) label: String,
    pub(super) lock_state: bool,
    pub(super) click_handler: EventHandler<MouseEvent>,
    pub(super) tooltip_text: String,
    pub(super) tooltip_position: TooltipPosition,
    pub(super) tooltip_anchor: TooltipAnchor,
    pub(super) width: KeyWidth,
}

impl From<&KeyPickerKeyModel> for KeyPickerKeyPresentation {
    fn from(props: &KeyPickerKeyModel) -> Self {
        let cell = props.cell.clone();
        let pick_handler = props.pick_handler;
        let key_code = cell.key_code();
        let label = cell.label().to_string();
        let width = cell.width();
        let cell_state = cell.state();
        let state = match cell_state {
            KeyCellState::Availability => ColorKeyState::Availability,
            KeyCellState::CurrentKey => ColorKeyState::CurrentKey,
            KeyCellState::Conflict { .. } => ColorKeyState::Conflict,
        };
        let ConflictTooltip {
            text: tooltip_text,
            tooltip_position,
            anchor: tooltip_anchor,
        } = ConflictTooltip::from(cell_state);
        let lock_state = !cell.pick_permission();
        let click_handler = EventHandler::new(move |_event: MouseEvent| {
            pick_handler.call(key_code);
        });
        Self {
            state,
            label,
            lock_state,
            click_handler,
            tooltip_text,
            tooltip_position,
            tooltip_anchor,
            width,
        }
    }
}

impl Layer for KeyPickerKeyPresentation {
    type Layer = PresentationLayer;
}

impl Presentation for KeyPickerKeyPresentation {
    type Model = KeyPickerKeyModel;
}
