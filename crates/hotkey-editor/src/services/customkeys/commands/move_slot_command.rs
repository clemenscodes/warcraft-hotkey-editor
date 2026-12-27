use stack_domain_driven_design_core::change::Change;
use stack_domain_driven_design_core::command::Command;
use stack_domain_driven_design_core::layer::ApplicationLayer;
use stack_domain_driven_design_core::layer::Layer;
use warcraft_keybinds::CustomKeys;
use warcraft_keybinds::GridLayout;
use warcraft_keybinds::GridSlotId;
use warcraft_keybinds::MoveRequest;

pub struct MoveSlotCommand {
    layout: GridLayout,
    slot_ids: Vec<GridSlotId>,
    moving_slot: GridSlotId,
    target_column: u8,
    target_row: u8,
    is_research_context: bool,
    prevent_swap: bool,
    prevent_co_move: bool,
    assign_hotkey_on_move: bool,
}

impl From<&MoveRequest<'_>> for MoveSlotCommand {
    fn from(request: &MoveRequest<'_>) -> Self {
        let layout = request.layout();
        let slot_ids = request.slot_ids().to_vec();
        let moving_slot = *request.moving_slot();
        let target_column = request.target_column();
        let target_row = request.target_row();
        let is_research_context = request.is_research_context();
        let prevent_swap = request.prevent_swap();
        let prevent_co_move = request.prevent_co_move();
        let assign_hotkey_on_move = request.assign_hotkey_on_move();
        Self {
            layout,
            slot_ids,
            moving_slot,
            target_column,
            target_row,
            is_research_context,
            prevent_swap,
            prevent_co_move,
            assign_hotkey_on_move,
        }
    }
}

impl Layer for MoveSlotCommand {
    type Layer = ApplicationLayer;
}

impl Command<CustomKeys> for MoveSlotCommand {
    type Outcome = ();

    fn change_aggregate(self, mut keys: CustomKeys) -> Change<CustomKeys, Self::Outcome> {
        let Self {
            layout,
            slot_ids,
            moving_slot,
            target_column,
            target_row,
            is_research_context,
            prevent_swap,
            prevent_co_move,
            assign_hotkey_on_move,
        } = self;
        let request = MoveRequest::new(
            layout,
            &slot_ids,
            &moving_slot,
            target_column,
            target_row,
            is_research_context,
        )
        .with_prevent_swap(prevent_swap)
        .with_prevent_co_move(prevent_co_move)
        .with_assign_hotkey_on_move(assign_hotkey_on_move);
        keys.move_slot(&request);
        Change::from((keys, ()))
    }
}

#[cfg(test)]
mod ddd_marker_tests {
    use super::MoveSlotCommand;
    use crate::services::customkeys::commands::assert_command;

    #[test]
    fn move_slot_is_a_command() {
        assert_command::<MoveSlotCommand>();
    }
}
