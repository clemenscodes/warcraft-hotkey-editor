use crate::services::game_reference::use_game_reference;
use dioxus::prelude::{EventHandler, MouseEvent, ReadableExt, Signal, WritableExt};
use std::collections::HashSet;
use warcraft_core_unit::UnitKind;

pub(super) struct UnitCategoryHeadingInputs {
    pub(super) category_kind: UnitKind,
    pub(super) collapse_state: bool,
    pub(super) collapsed_categories: Signal<HashSet<UnitKind>>,
}

pub(super) struct CategoryHeadingData {
    pub(super) label: String,
    pub(super) collapse_state: bool,
    pub(super) on_toggle: EventHandler<MouseEvent>,
}

impl From<UnitCategoryHeadingInputs> for CategoryHeadingData {
    fn from(inputs: UnitCategoryHeadingInputs) -> Self {
        let category_kind = inputs.category_kind;
        let label = category_kind.category_label().to_owned();
        let collapse_state = inputs.collapse_state;
        let mut collapsed_categories = inputs.collapsed_categories;
        let on_toggle = EventHandler::new(move |_event: MouseEvent| {
            let mut categories = collapsed_categories.write();
            if categories.contains(&category_kind) {
                categories.remove(&category_kind);
            } else {
                categories.insert(category_kind);
            }
        });
        Self {
            label,
            collapse_state,
            on_toggle,
        }
    }
}
use super::model::UnitCategorySectionModel;
use crate::components::app::components::shell::components::icons::IconUrl;
use crate::services::editor_state::context::use_editor_state;
use warcraft_core_identity::ObjectIdentity;

pub(super) struct UnitCardEntry {
    pub(super) unit_id: ObjectIdentity,
    pub(super) display_name: String,
    pub(super) icon_path: Option<IconUrl>,
    pub(super) unit_kind: UnitKind,
}

pub(super) struct UnitCategorySectionPresentation {
    pub(super) heading: CategoryHeadingData,
    pub(super) collapse_state: bool,
    pub(super) cards: Vec<UnitCardEntry>,
}

pub(super) fn use_unit_category_section(
    props: &UnitCategorySectionModel,
) -> UnitCategorySectionPresentation {
    let group = props.group.clone();
    let category_kind = group.kind();
    let editor = use_editor_state();
    let collapsed_categories = editor.collapsed_categories();
    let collapse_state = collapsed_categories.read().contains(&category_kind);
    let heading_inputs = UnitCategoryHeadingInputs {
        category_kind,
        collapse_state,
        collapsed_categories,
    };
    let heading = CategoryHeadingData::from(heading_inputs);
    let game_reference = use_game_reference();
    let reference_guard = game_reference.read();
    let catalog = reference_guard.catalog();
    let cards = group
        .entries()
        .iter()
        .map(|entry| {
            let unit_id = entry.identity();
            let object = catalog.maybe_object(unit_id);
            let object_name = object.and_then(|object| object.names().first().cloned());
            let display_name = object_name.unwrap_or_else(|| unit_id.text().to_owned());
            let object_icon = object.and_then(|object| object.icons().first());
            let icon_path = object_icon.map(|icon| IconUrl::from_database_path(icon));
            let unit_kind = entry.kind();
            UnitCardEntry {
                unit_id,
                display_name,
                icon_path,
                unit_kind,
            }
        })
        .collect();
    UnitCategorySectionPresentation {
        heading,
        collapse_state,
        cards,
    }
}
