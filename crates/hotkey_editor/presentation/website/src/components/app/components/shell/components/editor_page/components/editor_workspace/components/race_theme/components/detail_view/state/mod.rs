use super::presentation::UnitCommandGridSlots;
use hotkey_editor_application::custom_keys::query::override_target::OverrideTarget;
use hotkey_editor_application::identity::ObjectIdentity;

pub(super) enum DetailViewView {
    Vacancy(&'static str),
    Content(Box<DetailViewModel>),
}

pub(super) struct DetailViewModel {
    pub(super) unit_name: String,
    pub(super) unit_identity: ObjectIdentity,
    pub(super) portrait_address: Option<String>,
    pub(super) has_hero_attributes: bool,
    pub(super) grid_slots: UnitCommandGridSlots,
    pub(super) override_target: OverrideTarget,
}
