pub mod select_grid_layout_command;

#[cfg(test)]
pub(crate) fn assert_command<TheCommand>()
where
    TheCommand: stack_domain_driven_design_core::command::Command<warcraft_keybinds::GridLayout>,
{
}
