use super::model::IslandConflictUnitModel;
use crate::services::navigation::context::use_view_navigation;
use dioxus::prelude::{EventHandler, MouseEvent};
use warcraft_core_identity::ObjectIdentity;

pub(super) struct IslandConflictUnitPresentation {
    pub(super) icon_src: Option<String>,
    pub(super) icon_alt: String,
    pub(super) onclick: EventHandler<MouseEvent>,
    pub(super) name: String,
    pub(super) unit_id: ObjectIdentity,
}

pub(super) fn use_island_conflict_unit(
    props: &IslandConflictUnitModel,
) -> IslandConflictUnitPresentation {
    let name = props.name.clone();
    let unit_id = props.unit_id;
    let icon_src = props.icon_url.clone();
    let icon_alt = name.clone();
    let view_navigation = use_view_navigation();
    let onclick = EventHandler::new(move |_event: MouseEvent| view_navigation.open_unit(unit_id));
    IslandConflictUnitPresentation {
        icon_src,
        icon_alt,
        onclick,
        name,
        unit_id,
    }
}
