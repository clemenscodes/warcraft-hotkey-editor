use warcraft_core_hotkey::SystemHotkeyCategory;

pub(super) struct HeroSelectionHotkeysViewModel {
    pub(super) caption: &'static str,
}

pub(super) fn use_hero_selection_hotkeys_view() -> HeroSelectionHotkeysViewModel {
    let caption = SystemHotkeyCategory::HeroSelection
        .maybe_caption()
        .unwrap_or_default();
    HeroSelectionHotkeysViewModel { caption }
}
