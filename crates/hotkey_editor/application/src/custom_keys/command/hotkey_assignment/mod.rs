use crate::game_reference::GameReference;
use domain_driven_design_core::change::Change;
use domain_driven_design_core::command::Command;
use domain_driven_design_core::layer::{ApplicationLayer, Layer};
use keybind_core_custom_keys::CustomKeys;
use keybind_core_hotkey::{HotkeyTarget, HotkeyToken};
use keybind_core_modification::hotkey;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct HotkeyAssignment {
    game_reference: GameReference,
    target: HotkeyTarget,
    token: Option<HotkeyToken>,
}

impl From<(GameReference, HotkeyTarget, Option<HotkeyToken>)> for HotkeyAssignment {
    fn from(
        (game_reference, target, token): (GameReference, HotkeyTarget, Option<HotkeyToken>),
    ) -> Self {
        Self {
            game_reference,
            target,
            token,
        }
    }
}

impl Layer for HotkeyAssignment {
    type Layer = ApplicationLayer;
}

impl Command<CustomKeys> for HotkeyAssignment {
    type Outcome = ();

    fn change_aggregate(self, custom_keys: CustomKeys) -> Change<CustomKeys, Self::Outcome> {
        let assignment = hotkey::HotkeyAssignment::from((self.target, self.token));
        let catalog = self.game_reference.catalog();
        let custom_keys = assignment.change_keys(catalog, custom_keys);
        Change::from((custom_keys, ()))
    }
}
