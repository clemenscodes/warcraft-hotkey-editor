use stack_domain_driven_design_core::change::Change;
use stack_domain_driven_design_core::command::Command;
use stack_domain_driven_design_core::layer::ApplicationLayer;
use stack_domain_driven_design_core::layer::Layer;
use warcraft_keybinds::CustomKeys;
use warcraft_keybinds::KeyCode;
use warcraft_keybinds::WarcraftObjectId;

pub struct SystemHotkeyAssignment {
    section_id: WarcraftObjectId,
    code: KeyCode,
}

impl From<(WarcraftObjectId, KeyCode)> for SystemHotkeyAssignment {
    fn from((section_id, code): (WarcraftObjectId, KeyCode)) -> Self {
        Self { section_id, code }
    }
}

impl Layer for SystemHotkeyAssignment {
    type Layer = ApplicationLayer;
}

impl Command<CustomKeys> for SystemHotkeyAssignment {
    type Outcome = ();

    fn change_aggregate(self, mut keys: CustomKeys) -> Change<CustomKeys, Self::Outcome> {
        keys.set_system_hotkey(self.section_id, self.code);
        Change::from((keys, ()))
    }
}
