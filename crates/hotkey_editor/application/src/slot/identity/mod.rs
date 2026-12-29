use crate::hotkey::AbilityIdentity;
use crate::identity::ObjectIdentity;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub enum SlotIdentity {
    Ability { ability_identity: AbilityIdentity },
    OffState { ability_identity: AbilityIdentity },
    Command { command_identity: ObjectIdentity },
}

impl Layer for SlotIdentity {
    type Layer = ApplicationLayer;
}

impl SlotIdentity {
    pub fn object_identity(&self) -> ObjectIdentity {
        match self {
            Self::Ability { ability_identity } => ability_identity.object_identity(),
            Self::OffState { ability_identity } => ability_identity.object_identity(),
            Self::Command { command_identity } => *command_identity,
        }
    }

    pub fn text(&self) -> &'static str {
        self.object_identity().text()
    }
}

impl fmt::Display for SlotIdentity {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.text())
    }
}

#[cfg(test)]
pub(crate) mod tests {
    #[cfg(test)]
    use super::*;
    #[cfg(test)]
    use std::string::ToString;
    #[cfg(test)]
    pub mod fixture {
        use crate::hotkey::AbilityIdentity;
        use crate::identity::ObjectIdentity;
        use crate::slot::SlotIdentity;

        pub fn ability_factory(text: &'static str) -> SlotIdentity {
            let ability_identity = AbilityIdentity::from(ObjectIdentity::new(text));
            SlotIdentity::Ability { ability_identity }
        }

        pub fn off_state_factory(text: &'static str) -> SlotIdentity {
            let ability_identity = AbilityIdentity::from(ObjectIdentity::new(text));
            SlotIdentity::OffState { ability_identity }
        }

        pub fn command_factory(text: &'static str) -> SlotIdentity {
            let command_identity = ObjectIdentity::new(text);
            SlotIdentity::Command { command_identity }
        }
    }

    #[test]
    fn a_slot_reads_as_the_identity_of_its_object() {
        let slot_identities = [
            fixture::ability_factory("Ahrl"),
            fixture::off_state_factory("Ahrl"),
            fixture::command_factory("CmdAttack"),
        ];

        let texts = slot_identities.map(|slot_identity| slot_identity.to_string());

        assert_eq!(texts, ["Ahrl", "Ahrl", "CmdAttack"]);
    }

    #[test]
    fn a_slot_contains_the_identity_of_its_object() {
        let slot_identities = [
            fixture::ability_factory("Ahrl"),
            fixture::command_factory("CmdMove"),
        ];

        let object_identities = slot_identities
            .map(|slot_identity| slot_identity.object_identity());

        let expectation = ["Ahrl", "CmdMove"].map(ObjectIdentity::from);
        assert_eq!(object_identities, expectation);
    }

    #[test]
    fn an_ability_and_its_off_state_are_two_slots_of_the_same_object() {
        let ability = fixture::ability_factory("AHbh");

        let off_state = fixture::off_state_factory("AHbh");

        assert_eq!(ability.object_identity(), off_state.object_identity());
        assert_ne!(ability, off_state);
    }
}
