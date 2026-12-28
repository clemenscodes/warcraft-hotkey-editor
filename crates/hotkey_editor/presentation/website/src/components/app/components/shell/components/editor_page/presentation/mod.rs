use super::model::EditorPageModel;
use crate::components::app::route::Route;
use crate::services::game_reference::use_game_reference;
use crate::services::navigation::app_view::AppView;
use crate::services::navigation::context::use_view_navigation;
use crate::services::navigation::editor_navigation::DecodedEditorNavigation;
use dioxus::prelude::ReadableExt;
use dioxus::prelude::{router, use_effect, use_reactive};

pub(super) fn use_editor_page(props: &EditorPageModel) {
    let game_reference = use_game_reference();
    let navigation = use_view_navigation();
    let rendered_route = Route::Editor {
        race: props.race.clone(),
        mode: props.mode.clone(),
        unit: props.unit.clone(),
        search_query: props.search_query.clone(),
    };
    let navigation_snapshot = DecodedEditorNavigation::decode(
        &game_reference.read(),
        props.race.as_deref(),
        props.mode.as_deref(),
        props.unit.as_deref(),
        props.search_query.as_deref(),
    );
    use_effect(use_reactive!(|navigation_snapshot, rendered_route| {
        let current_state = router().current::<Route>() == rendered_route;
        let navigation_snapshot = current_state.then_some(navigation_snapshot);
        navigation_snapshot
            .iter()
            .for_each(|snapshot| navigation.restore(AppView::Editor, snapshot));
    }));
}
