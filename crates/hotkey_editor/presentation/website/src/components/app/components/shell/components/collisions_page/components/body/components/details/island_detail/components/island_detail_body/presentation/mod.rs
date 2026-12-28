use super::model::IslandDetailBodyModel;
use crate::components::app::components::shell::components::collisions_page::presentation::IslandView;
use dioxus::prelude::{ReadableExt, Signal};

pub(super) const EMPTY_PROMPT: &str = "Select a collision to inspect.";

pub(super) fn resolve_selection(
    props: &IslandDetailBodyModel,
    selected_island: Signal<Option<String>>,
) -> Option<IslandView> {
    let selected_key = selected_island.read().clone();
    let key = selected_key?;
    props
        .islands
        .iter()
        .find(|island| island.key() == key)
        .cloned()
}
