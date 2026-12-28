#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub enum HotkeyBadgeState {
    #[default]
    Standard,
    Passivity,
    Conflict,
}
