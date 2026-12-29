use crate::components::app::components::shell::components::icons::{ICON_MOON, ICON_SKULL};
use hotkey_editor_application::statistics::regeneration::RegenerationType;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub(crate) struct RegenerationMark {
    icon: &'static str,
    meaning: &'static str,
}

const NIGHT_MARK: RegenerationMark = RegenerationMark {
    icon: ICON_MOON,
    meaning: "Regenerates only at night",
};
const BLIGHT_MARK: RegenerationMark = RegenerationMark {
    icon: ICON_SKULL,
    meaning: "Regenerates only on blight",
};

impl RegenerationMark {
    pub(crate) fn resolve_condition(regeneration_type: RegenerationType) -> Option<Self> {
        match regeneration_type {
            RegenerationType::Night => Some(NIGHT_MARK),
            RegenerationType::Blight => Some(BLIGHT_MARK),
            RegenerationType::AnyTime | RegenerationType::Absence => None,
        }
    }

    pub(crate) fn icon(&self) -> &'static str {
        self.icon
    }

    pub(crate) fn meaning(&self) -> &'static str {
        self.meaning
    }
}
