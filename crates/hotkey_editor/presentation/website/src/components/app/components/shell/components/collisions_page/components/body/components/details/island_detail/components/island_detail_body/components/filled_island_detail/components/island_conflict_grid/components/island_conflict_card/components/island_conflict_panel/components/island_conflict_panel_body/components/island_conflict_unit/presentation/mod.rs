use super::model::IslandConflictUnitModel;
use crate::services::navigation::context::use_view_navigation;
use dioxus::prelude::{EventHandler, MouseEvent};
use hotkey_editor_application::identity::ObjectIdentity;

pub(super) struct IslandConflictUnitPresentation {
    pub(super) icon_source: Option<String>,
    pub(super) icon_alternative: String,
    pub(super) click_handler: EventHandler<MouseEvent>,
    pub(super) name: String,
    pub(super) unit_identity: ObjectIdentity,
}

pub(super) fn use_island_conflict_unit(
    props: &IslandConflictUnitModel,
) -> IslandConflictUnitPresentation {
    let name = props.name.clone();
    let unit_identity = props.unit_identity;
    let icon_source = props.icon_address.clone();
    let icon_alternative = name.clone();
    let view_navigation = use_view_navigation();
    let click_handler = EventHandler::new(move |_event: MouseEvent| {
        view_navigation.open_unit(unit_identity)
    });
    IslandConflictUnitPresentation {
        icon_source,
        icon_alternative,
        click_handler,
        name,
        unit_identity,
    }
}
