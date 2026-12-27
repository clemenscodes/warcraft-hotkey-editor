use stack_domain_driven_design_core::change::Change;
use stack_domain_driven_design_core::command::Command;
use stack_domain_driven_design_core::layer::ApplicationLayer;
use stack_domain_driven_design_core::layer::Layer;
use warcraft_keybinds::CustomKeys;
use warcraft_keybinds::HotkeyTarget;
use warcraft_keybinds::HotkeyToken;

pub struct SetHotkeyCommand {
    target: HotkeyTarget,
    token: Option<HotkeyToken>,
}

impl SetHotkeyCommand {
    pub fn new(target: HotkeyTarget, token: Option<HotkeyToken>) -> Self {
        Self { target, token }
    }
}

impl Layer for SetHotkeyCommand {
    type Layer = ApplicationLayer;
}

impl Command<CustomKeys> for SetHotkeyCommand {
    type Outcome = ();

    fn change_aggregate(self, mut keys: CustomKeys) -> Change<CustomKeys, Self::Outcome> {
        keys.set_hotkey(self.target, self.token);
        Change::from((keys, ()))
    }
}

#[cfg(test)]
mod ddd_marker_tests {
    use super::SetHotkeyCommand;
    use crate::services::customkeys::commands::assert_command;

    #[test]
    fn set_hotkey_is_a_command() {
        assert_command::<SetHotkeyCommand>();
    }
}
