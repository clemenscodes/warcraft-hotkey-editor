use super::model::IslandConflictAbilityModel;
use crate::services::carriers::InspectedAbility;
use dioxus::prelude::{EventHandler, MouseEvent, Signal, WritableExt, use_signal};
use warcraft_core_identity::ObjectIdentity;

pub(super) struct IslandConflictAbilityPresentation {
    pub(super) open_state: Signal<Option<InspectedAbility>>,
    pub(super) icon_src: Option<String>,
    pub(super) icon_alt: String,
    pub(super) onclick: EventHandler<MouseEvent>,
    pub(super) ability_name: String,
    pub(super) ability_id: ObjectIdentity,
    pub(super) extra_count: usize,
}

pub(super) fn use_island_conflict_ability(
    props: &IslandConflictAbilityModel,
) -> IslandConflictAbilityPresentation {
    let mut open_state = use_signal(|| None::<InspectedAbility>);
    let inspection = props.inspection.clone();
    let onclick = EventHandler::new(move |_event: MouseEvent| {
        let open_inspection = inspection.clone();
        open_state.set(Some(open_inspection));
    });
    let ability_name = props.ability_name.clone();
    let icon_src = props.icon_url.clone();
    let icon_alt = ability_name.clone();
    let ability_id = props.ability_id;
    let extra_count = props.extra_count;
    IslandConflictAbilityPresentation {
        open_state,
        icon_src,
        icon_alt,
        onclick,
        ability_name,
        ability_id,
        extra_count,
    }
}
