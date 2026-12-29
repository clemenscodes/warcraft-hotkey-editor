use super::model::IslandConflictAbilityModel;
use crate::services::carriers::InspectedAbility;
use dioxus::prelude::{EventHandler, MouseEvent, Signal, WritableExt, use_signal};
use hotkey_editor_application::identity::ObjectIdentity;

pub(super) struct IslandConflictAbilityPresentation {
    pub(super) open_state: Signal<Option<InspectedAbility>>,
    pub(super) icon_source: Option<String>,
    pub(super) icon_alternative: String,
    pub(super) click_handler: EventHandler<MouseEvent>,
    pub(super) ability_name: String,
    pub(super) ability_identity: ObjectIdentity,
    pub(super) extra_count: usize,
}

pub(super) fn use_island_conflict_ability(
    props: &IslandConflictAbilityModel,
) -> IslandConflictAbilityPresentation {
    let mut open_state = use_signal(|| None::<InspectedAbility>);
    let inspection = props.inspection.clone();
    let click_handler = EventHandler::new(move |_event: MouseEvent| {
        let open_inspection = inspection.clone();
        open_state.set(Some(open_inspection));
    });
    let ability_name = props.ability_name.clone();
    let icon_source = props.icon_address.clone();
    let icon_alternative = ability_name.clone();
    let ability_identity = props.ability_identity;
    let extra_count = props.extra_count;
    IslandConflictAbilityPresentation {
        open_state,
        icon_source,
        icon_alternative,
        click_handler,
        ability_name,
        ability_identity,
        extra_count,
    }
}
