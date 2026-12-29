mod group;

use crate::identity::ObjectIdentity;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
pub use group::SlotGroup;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct SystemHotkeySlot {
    section: ObjectIdentity,
    label: String,
}

impl Layer for SystemHotkeySlot {
    type Layer = ApplicationLayer;
}

impl SystemHotkeySlot {
    pub fn section(&self) -> ObjectIdentity {
        self.section
    }

    pub fn label(&self) -> &str {
        &self.label
    }

    pub fn resolve_group(group: SlotGroup) -> Vec<Self> {
        let slot = |(section, label): (&'static str, &str)| Self {
            section: ObjectIdentity::new(section),
            label: String::from(label),
        };
        match group {
            SlotGroup::Inventory => [
                ("itm1", "Slot 1"),
                ("itm2", "Slot 2"),
                ("itm3", "Slot 3"),
                ("itm4", "Slot 4"),
                ("itm5", "Slot 5"),
                ("itm6", "Slot 6"),
            ]
            .map(slot)
            .to_vec(),
            SlotGroup::HeroSelection => {
                [("her1", "Hero 1"), ("her2", "Hero 2"), ("her3", "Hero 3")]
                    .map(slot)
                    .to_vec()
            }
            SlotGroup::ControlGroup => [
                ("Ctr1", "1"),
                ("Ctr2", "2"),
                ("Ctr3", "3"),
                ("Ctr4", "4"),
                ("Ctr5", "5"),
                ("Ctr6", "6"),
                ("Ctr7", "7"),
                ("Ctr8", "8"),
                ("Ctr9", "9"),
                ("Ctr0", "10"),
            ]
            .map(slot)
            .to_vec(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_slots_of_every_group_are_in_their_order() {
        let groups = [
            SlotGroup::Inventory,
            SlotGroup::HeroSelection,
            SlotGroup::ControlGroup,
        ];

        let texts = groups.map(|group| {
            let slots = SystemHotkeySlot::resolve_group(group);
            let slot_texts = slots
                .iter()
                .map(|slot| format!("{} {}", slot.section(), slot.label()));
            slot_texts.collect::<Vec<_>>().join(", ")
        });

        let expectation = [
            "itm1 Slot 1, itm2 Slot 2, itm3 Slot 3, itm4 Slot 4, itm5 Slot 5, itm6 Slot 6",
            "her1 Hero 1, her2 Hero 2, her3 Hero 3",
            "Ctr1 1, Ctr2 2, Ctr3 3, Ctr4 4, Ctr5 5, Ctr6 6, Ctr7 7, Ctr8 8, Ctr9 9, Ctr0 10",
        ];
        assert_eq!(texts, expectation);
    }
}
