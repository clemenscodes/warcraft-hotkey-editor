use crate::components::app::components::shell::components::icons::{ICON_MOON, ICON_SKULL};
use warcraft_core_unit::RegenerationType;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub(crate) struct RegenMark {
    icon: &'static str,
    meaning: &'static str,
}

const NIGHT_MARK: RegenMark = RegenMark {
    icon: ICON_MOON,
    meaning: "Regenerates only at night",
};
const BLIGHT_MARK: RegenMark = RegenMark {
    icon: ICON_SKULL,
    meaning: "Regenerates only on blight",
};

impl RegenMark {
    pub(crate) fn for_regen_type(regen_type: RegenerationType) -> Option<Self> {
        match regen_type {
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
