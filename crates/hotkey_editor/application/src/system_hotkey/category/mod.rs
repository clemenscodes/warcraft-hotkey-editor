use crate::system_hotkey::slot::SlotGroup;
use crate::system_hotkey::{SystemHotkey, SystemHotkeyClass, SystemHotkeySlot};
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub enum SystemHotkeyCategory {
    Inventory,
    HeroSelection,
    ControlGroup,
    GeneralCommand,
    Menu,
    Camera,
    Observer,
    Replay,
}

impl Layer for SystemHotkeyCategory {
    type Layer = ApplicationLayer;
}

impl SystemHotkeyCategory {
    pub const CATEGORIES: [Self; 8] = [
        Self::Inventory,
        Self::HeroSelection,
        Self::ControlGroup,
        Self::GeneralCommand,
        Self::Menu,
        Self::Camera,
        Self::Observer,
        Self::Replay,
    ];

    pub fn maybe_caption(&self) -> Option<&'static str> {
        match self {
            Self::Inventory => Some("Drag a slot onto another to swap their keys."),
            Self::HeroSelection => Some("Hotkeys for selecting your heroes by index."),
            Self::ControlGroup => Some("Hotkeys for control groups 1–10."),
            Self::GeneralCommand | Self::Menu | Self::Camera | Self::Observer | Self::Replay => {
                None
            }
        }
    }

    pub fn select_hotkeys<'hotkey>(
        &self,
        system_hotkeys: &'hotkey [SystemHotkey],
    ) -> Vec<&'hotkey SystemHotkey> {
        match self {
            Self::Inventory => Self::select_group(SlotGroup::Inventory, system_hotkeys),
            Self::HeroSelection => Self::select_group(SlotGroup::HeroSelection, system_hotkeys),
            Self::ControlGroup => Self::select_group(SlotGroup::ControlGroup, system_hotkeys),
            Self::GeneralCommand => Self::select_general_commands(system_hotkeys),
            Self::Menu => Self::select_class(SystemHotkeyClass::Menu, system_hotkeys),
            Self::Camera => Self::select_class(SystemHotkeyClass::Camera, system_hotkeys),
            Self::Observer => Self::select_class(SystemHotkeyClass::Observer, system_hotkeys),
            Self::Replay => Self::select_class(SystemHotkeyClass::Replay, system_hotkeys),
        }
    }

    fn select_group(group: SlotGroup, system_hotkeys: &[SystemHotkey]) -> Vec<&SystemHotkey> {
        let slots = SystemHotkeySlot::resolve_group(group);
        let group_hotkeys = slots.iter().filter_map(|slot| {
            system_hotkeys
                .iter()
                .find(|system_hotkey| system_hotkey.section == slot.section())
        });
        group_hotkeys.collect()
    }

    fn select_class(
        class: SystemHotkeyClass,
        system_hotkeys: &[SystemHotkey],
    ) -> Vec<&SystemHotkey> {
        let class_hotkeys = system_hotkeys
            .iter()
            .filter(|system_hotkey| system_hotkey.class == class);
        class_hotkeys.collect()
    }

    fn select_general_commands(system_hotkeys: &[SystemHotkey]) -> Vec<&SystemHotkey> {
        let slots = [SlotGroup::Inventory, SlotGroup::HeroSelection]
            .map(SystemHotkeySlot::resolve_group)
            .concat();
        let game_hotkeys = Self::select_class(SystemHotkeyClass::Game, system_hotkeys);
        let general_hotkeys = game_hotkeys.into_iter().filter(|system_hotkey| {
            slots
                .iter()
                .all(|slot| slot.section() != system_hotkey.section)
        });
        general_hotkeys.collect()
    }
}

impl fmt::Display for SystemHotkeyCategory {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let label = match self {
            Self::Inventory => "Inventory",
            Self::HeroSelection => "Hero Selection",
            Self::ControlGroup => "Control Groups",
            Self::GeneralCommand => "General Commands",
            Self::Menu => "Menu",
            Self::Camera => "Camera",
            Self::Observer => "Observer Mode",
            Self::Replay => "Replay",
        };
        formatter.write_str(label)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::identity::ObjectIdentity;

    fn system_hotkey_factory(section: &'static str, class: SystemHotkeyClass) -> SystemHotkey {
        SystemHotkey {
            section: ObjectIdentity::from(section),
            comment: String::from(section),
            class,
        }
    }

    #[test]
    fn every_category_selects_its_hotkeys_in_its_order() {
        let system_hotkeys = [
            ("itm2", SystemHotkeyClass::Game),
            ("QSav", SystemHotkeyClass::Game),
            ("ITM1", SystemHotkeyClass::Game),
            ("her1", SystemHotkeyClass::Game),
            ("Ctr0", SystemHotkeyClass::ControlGroup),
            ("Ctr1", SystemHotkeyClass::ControlGroup),
            ("Menu", SystemHotkeyClass::Menu),
            ("Came", SystemHotkeyClass::Camera),
            ("THer", SystemHotkeyClass::Observer),
            ("TRpl", SystemHotkeyClass::Replay),
        ]
        .map(|(section, class)| system_hotkey_factory(section, class));

        let sections = SystemHotkeyCategory::CATEGORIES.map(|category| {
            let category_hotkeys = category.select_hotkeys(&system_hotkeys);
            let texts = category_hotkeys
                .iter()
                .map(|system_hotkey| system_hotkey.section.text());
            texts.collect::<Vec<_>>().join(" ")
        });

        let expectation = [
            "ITM1 itm2",
            "her1",
            "Ctr1 Ctr0",
            "QSav",
            "Menu",
            "Came",
            "THer",
            "TRpl",
        ];
        assert_eq!(sections, expectation);
    }

    #[test]
    fn only_the_categories_with_slots_have_a_caption() {
        let category_texts = SystemHotkeyCategory::CATEGORIES
            .map(|category| category.maybe_caption());

        let expectation = [
            Some("Drag a slot onto another to swap their keys."),
            Some("Hotkeys for selecting your heroes by index."),
            Some("Hotkeys for control groups 1–10."),
            None,
            None,
            None,
            None,
            None,
        ];
        assert_eq!(category_texts, expectation);
    }

    #[test]
    fn every_category_reads_as_its_title() {
        let labels = SystemHotkeyCategory::CATEGORIES.map(|category| category.to_string());

        let expectation = [
            "Inventory",
            "Hero Selection",
            "Control Groups",
            "General Commands",
            "Menu",
            "Camera",
            "Observer Mode",
            "Replay",
        ];
        assert_eq!(labels, expectation);
    }
}
