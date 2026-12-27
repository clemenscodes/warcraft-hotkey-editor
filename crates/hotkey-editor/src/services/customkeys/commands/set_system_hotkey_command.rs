use stack_domain_driven_design_core::change::Change;
use stack_domain_driven_design_core::command::Command;
use stack_domain_driven_design_core::layer::ApplicationLayer;
use stack_domain_driven_design_core::layer::Layer;
use warcraft_keybinds::CustomKeys;
use warcraft_keybinds::KeyCode;
use warcraft_keybinds::WarcraftObjectId;

pub struct SetSystemHotkeyCommand {
    section_id: WarcraftObjectId,
    code: KeyCode,
}

impl SetSystemHotkeyCommand {
    pub fn new(section_id: WarcraftObjectId, code: KeyCode) -> Self {
        Self { section_id, code }
    }
}

impl Layer for SetSystemHotkeyCommand {
    type Layer = ApplicationLayer;
}

impl Command<CustomKeys> for SetSystemHotkeyCommand {
    type Outcome = ();

    fn change_aggregate(self, mut keys: CustomKeys) -> Change<CustomKeys, Self::Outcome> {
        keys.set_system_hotkey(self.section_id, self.code);
        Change::from((keys, ()))
    }
}

#[cfg(test)]
mod ddd_marker_tests {
    use super::SetSystemHotkeyCommand;
    use crate::services::customkeys::commands::assert_command;

    #[test]
    fn set_system_hotkey_is_a_command() {
        assert_command::<SetSystemHotkeyCommand>();
    }
}
