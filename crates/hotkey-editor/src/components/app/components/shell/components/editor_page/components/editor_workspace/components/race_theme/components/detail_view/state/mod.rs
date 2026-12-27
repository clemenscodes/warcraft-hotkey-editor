use super::presentation::UnitCommandGridSlots;
use hotkey_editor_application::custom_keys::query::override_target::OverrideTargetView;
use warcraft_api::WarcraftObjectId;

pub(super) enum DetailViewView {
    Empty(&'static str),
    Loaded(Box<DetailViewModel>),
}

pub(super) struct DetailViewModel {
    pub(super) unit_name: &'static str,
    pub(super) unit_id: WarcraftObjectId,
    pub(super) portrait_url: Option<String>,
    pub(super) has_hero_attributes: bool,
    pub(super) grid_slots: UnitCommandGridSlots,
    pub(super) override_target: OverrideTargetView,
}
