pub mod record_snapshot_command;
pub mod redo_edit_command;
pub mod undo_edit_command;

#[cfg(test)]
pub(crate) fn assert_command<TheCommand>()
where
    TheCommand: stack_domain_driven_design_core::command::Command<warcraft_keybinds::EditorHistory>,
{
}
