#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum OverrideEditTarget {
    Hotkey,
    ResearchHotkey,
    AlternativeHotkey,
    UpgradeHotkey,
}
