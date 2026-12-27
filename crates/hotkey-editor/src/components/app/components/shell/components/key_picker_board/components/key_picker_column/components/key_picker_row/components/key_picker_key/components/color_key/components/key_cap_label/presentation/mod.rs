use crate::components::app::components::shell::components::icons::{
    ICON_ARROW_DOWN, ICON_ARROW_LEFT, ICON_ARROW_RIGHT, ICON_ARROW_UP,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub(super) enum KeyCapGlyph {
    Icon {
        icon: &'static str,
        name: &'static str,
    },
    Text,
}

impl From<&str> for KeyCapGlyph {
    fn from(label: &str) -> Self {
        match label {
            "↑" => Self::Icon {
                icon: ICON_ARROW_UP,
                name: "Up arrow",
            },
            "←" => Self::Icon {
                icon: ICON_ARROW_LEFT,
                name: "Left arrow",
            },
            "↓" => Self::Icon {
                icon: ICON_ARROW_DOWN,
                name: "Down arrow",
            },
            "→" => Self::Icon {
                icon: ICON_ARROW_RIGHT,
                name: "Right arrow",
            },
            _ => Self::Text,
        }
    }
}
