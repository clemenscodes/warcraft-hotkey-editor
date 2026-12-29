use crate::slot::{CardContext, SlotIdentity};
use domain_driven_design_application::layer::{ApplicationLayer, Layer};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub struct SlotSelection {
    pub slot_identity: SlotIdentity,
    pub card_context: CardContext,
}

impl Layer for SlotSelection {
    type Layer = ApplicationLayer;
}

impl From<(SlotIdentity, CardContext)> for SlotSelection {
    fn from((slot_identity, card_context): (SlotIdentity, CardContext)) -> Self {
        Self {
            slot_identity,
            card_context,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::identity::ObjectIdentity;

    #[test]
    fn a_selection_has_a_slot_and_its_card() {
        let command_identity = ObjectIdentity::from("CmdMove");
        let slot_identity = SlotIdentity::Command { command_identity };

        let selection = SlotSelection::from((slot_identity, CardContext::CommandCard));

        assert_eq!(selection.slot_identity, slot_identity);
        assert_eq!(selection.card_context, CardContext::CommandCard);
    }
}
