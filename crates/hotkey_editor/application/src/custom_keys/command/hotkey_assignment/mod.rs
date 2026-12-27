use stack_domain_driven_design_core::change::Change;
use stack_domain_driven_design_core::command::Command;
use stack_domain_driven_design_core::layer::ApplicationLayer;
use stack_domain_driven_design_core::layer::Layer;
use warcraft_keybinds::CustomKeys;
use warcraft_keybinds::HotkeyTarget;
use warcraft_keybinds::HotkeyToken;

pub struct HotkeyAssignment {
    target: HotkeyTarget,
    token: Option<HotkeyToken>,
}

impl From<(HotkeyTarget, Option<HotkeyToken>)> for HotkeyAssignment {
    fn from((target, token): (HotkeyTarget, Option<HotkeyToken>)) -> Self {
        Self { target, token }
    }
}

impl Layer for HotkeyAssignment {
    type Layer = ApplicationLayer;
}

impl Command<CustomKeys> for HotkeyAssignment {
    type Outcome = ();

    fn change_aggregate(self, mut keys: CustomKeys) -> Change<CustomKeys, Self::Outcome> {
        keys.set_hotkey(self.target, self.token);
        Change::from((keys, ()))
    }
}
