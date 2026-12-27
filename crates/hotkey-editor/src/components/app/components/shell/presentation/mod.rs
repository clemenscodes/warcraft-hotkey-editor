mod route_snapshot_codec;

use crate::components::app::route::Route;
use crate::persistence::custom_keys_persistence::CustomKeysPersistence;
use crate::persistence::editor_preferences_persistence::UpdateHotkeysOnMovePersistence;
use crate::persistence::grid_layout_persistence::GridLayoutPersistence;
use crate::services::collision_selection::context::use_collision_selection_provider;
use crate::services::customkeys::service::CustomKeysService;
use crate::services::customkeys::upload_status::UploadStatus;
use crate::services::drag_state::DragState;
use crate::services::drag_state::context::use_drag_state_provider;
use crate::services::editor_state::context::use_editor_state_provider;
use crate::services::game_reference::use_game_reference_provider;
use crate::services::grid_layout::service::GridLayoutService;
use crate::services::navigation::app_view::AppView;
use crate::services::navigation::app_view::CollisionKind;
use crate::services::navigation::context::use_view_navigation_provider;
use crate::services::navigation::editor_navigation::DecodedEditorNavigation;
use crate::services::navigation::navigation_command::{NavigationCommand, NavigationHistoryMode};
use crate::services::navigation::navigation_snapshot::NavigationSnapshot;
use crate::services::resolve_selection::context::use_resolve_selection_provider;
use crate::services::undo::UndoHistory;
use crate::services::unit_catalog::context::use_unit_catalog_provider;
use dioxus::prelude::{
    Callback, Event, EventHandler, KeyboardData, KeyboardEvent, ReadableExt, Signal, WritableExt,
    router, use_callback, use_context_provider, use_effect, use_hook, use_navigator, use_signal,
};
use hotkey_editor_application::game_reference::GameReference;
use keybind_core_custom_keys::CustomKeys;
use keybind_core_editor_history::snapshot::EditorSnapshot;
use keybind_core_layout::GridLayout;

#[derive(Clone)]
pub(super) struct RouteBootstrap {
    pub(super) canonical_route: Route,
    pub(super) needs_canonicalize: bool,
    pub(super) view: AppView,
    pub(super) navigation: DecodedEditorNavigation,
    pub(super) selected_island: Option<String>,
    pub(super) selected_hotkey_unit: Option<String>,
    pub(super) selected_unit_position: Option<String>,
    pub(super) selected_move_category: Option<String>,
}

impl From<(&GameReference, &Route)> for RouteBootstrap {
    fn from((game_reference, initial_route): (&GameReference, &Route)) -> Self {
        let snapshot = NavigationSnapshot::from((game_reference, initial_route));
        let canonical_route = Route::from(&snapshot);
        let needs_canonicalize = *initial_route != canonical_route;
        let view = match &snapshot {
            NavigationSnapshot::Editor(_) => AppView::Editor,
            NavigationSnapshot::Collisions { kind, .. } => AppView::Collisions { kind: *kind },
            NavigationSnapshot::Resolve { .. } => AppView::Resolve,
        };
        let navigation = match &snapshot {
            NavigationSnapshot::Editor(navigation) => navigation.clone(),
            _ => DecodedEditorNavigation::decode(game_reference, None, None, None, None),
        };
        let selected_island = match &snapshot {
            NavigationSnapshot::Collisions {
                kind: CollisionKind::Positions,
                entry,
            } => entry.clone(),
            _ => None,
        };
        let selected_hotkey_unit = match &snapshot {
            NavigationSnapshot::Collisions {
                kind: CollisionKind::Hotkeys,
                entry,
            } => entry.clone(),
            _ => None,
        };
        let selected_unit_position = match &snapshot {
            NavigationSnapshot::Collisions {
                kind: CollisionKind::UnitPositions,
                entry,
            } => entry.clone(),
            _ => None,
        };
        let selected_move_category = match &snapshot {
            NavigationSnapshot::Resolve { entry } => entry.clone(),
            _ => None,
        };
        Self {
            canonical_route,
            needs_canonicalize,
            view,
            navigation,
            selected_island,
            selected_hotkey_unit,
            selected_unit_position,
            selected_move_category,
        }
    }
}

pub(super) struct ShellModel {
    pub(super) handle_keydown: EventHandler<KeyboardEvent>,
}

fn use_custom_keys_document(game_reference: Signal<GameReference>) -> Signal<Option<CustomKeys>> {
    let loaded_keys = use_signal::<Option<CustomKeys>>(|| {
        let stored_text = CustomKeysPersistence::load();
        let stored_text = stored_text.unwrap_or_default();
        let initial_file = game_reference.peek().parse_keys(&stored_text);
        let canonical_text = initial_file.to_string();
        CustomKeysPersistence::save(&canonical_text);
        Some(initial_file)
    });
    use_effect(move || {
        let read_guard = loaded_keys.read();
        let Some(file) = read_guard.as_ref() else {
            return;
        };
        let canonical_text = file.to_string();
        CustomKeysPersistence::save(&canonical_text);
    });
    let custom_keys_service = CustomKeysService::from((loaded_keys, game_reference));
    use_context_provider(|| custom_keys_service);
    use_context_provider(|| loaded_keys);
    loaded_keys
}

fn use_grid_layout_document() -> Signal<GridLayout> {
    let grid_layout =
        use_signal::<GridLayout>(|| GridLayoutPersistence::load().unwrap_or_default());
    use_effect(move || {
        let snapshot = *grid_layout.read();
        GridLayoutPersistence::save(snapshot);
    });
    let grid_layout_service = GridLayoutService::from(grid_layout);
    use_context_provider(|| grid_layout_service);
    use_context_provider(|| grid_layout);
    grid_layout
}

fn use_editor_preferences() -> Signal<bool> {
    let update_hotkeys_on_move = use_signal(UpdateHotkeysOnMovePersistence::load);
    use_effect(move || {
        let toggle_state = *update_hotkeys_on_move.read();
        UpdateHotkeysOnMovePersistence::save(toggle_state);
    });
    update_hotkeys_on_move
}

fn use_editor_history(
    loaded_keys: Signal<Option<CustomKeys>>,
    game_reference: Signal<GameReference>,
    grid_layout: Signal<GridLayout>,
) {
    let undo_history = UndoHistory::use_history(loaded_keys, game_reference, grid_layout);
    use_context_provider(|| undo_history);
    use_effect(move || {
        let keys_text = loaded_keys
            .read()
            .as_ref()
            .map(|file| file.to_string())
            .unwrap_or_default();
        let grid_layout_text = grid_layout.read().to_string();
        let snapshot = EditorSnapshot::from((keys_text, grid_layout_text));
        undo_history.record(snapshot);
    });
    use_hook(move || undo_history.install_keyboard_shortcuts());
    use_effect(move || undo_history.edit_history_by_key());
}

fn use_route_bootstrap(game_reference: Signal<GameReference>) -> RouteBootstrap {
    let initial_route = router().current::<Route>();
    let bootstrap = RouteBootstrap::from((&*game_reference.peek(), &initial_route));
    let navigator = use_navigator();
    let needs_canonicalize = bootstrap.needs_canonicalize;
    let canonical_route = bootstrap.canonical_route.clone();
    use_effect(move || {
        let current_route = router().current::<Route>();
        let still_initial = current_route == initial_route;
        if needs_canonicalize && still_initial {
            navigator.replace(canonical_route.clone());
        }
    });
    bootstrap
}

fn use_navigation_dispatch() -> Callback<NavigationCommand> {
    let navigator = use_navigator();
    use_callback(move |command: NavigationCommand| {
        let snapshot = command.snapshot();
        let route = Route::from(snapshot);
        match command.history_mode() {
            NavigationHistoryMode::Push => {
                navigator.push(route);
            }
            NavigationHistoryMode::Replace => {
                navigator.replace(route);
            }
        }
    })
}

fn use_app_keydown(drag_state: DragState) -> EventHandler<KeyboardEvent> {
    let mut dragging_slot = drag_state.dragging_slot();
    let mut drop_target_tile = drag_state.drop_target_tile();
    let mut drag_follower = drag_state.drag_follower();
    EventHandler::new(move |event: Event<KeyboardData>| {
        let key_value = event.data().key().to_string();
        if key_value != "Escape" {
            return;
        }
        if dragging_slot.read().is_some() {
            event.prevent_default();
            dragging_slot.set(None);
            drop_target_tile.set(None);
            drag_follower.set(None);
        }
    })
}

pub(super) fn use_shell() -> ShellModel {
    let game_reference = use_game_reference_provider();
    let loaded_keys = use_custom_keys_document(game_reference);
    let grid_layout = use_grid_layout_document();
    let update_hotkeys_on_move = use_editor_preferences();
    use_editor_history(loaded_keys, game_reference, grid_layout);
    let bootstrap = use_route_bootstrap(game_reference);
    let RouteBootstrap {
        view,
        navigation,
        selected_island,
        selected_hotkey_unit,
        selected_unit_position,
        selected_move_category,
        ..
    } = bootstrap;
    let collision_selection = use_collision_selection_provider(
        selected_island,
        selected_hotkey_unit,
        selected_unit_position,
    );
    let resolve_selection = use_resolve_selection_provider(selected_move_category);
    let navigation_dispatch = use_navigation_dispatch();
    use_view_navigation_provider(
        view,
        navigation,
        collision_selection,
        resolve_selection,
        navigation_dispatch,
        game_reference,
    );
    use_editor_state_provider(update_hotkeys_on_move);
    use_unit_catalog_provider();
    let drag_state = use_drag_state_provider();
    let upload_status = use_signal::<UploadStatus>(|| UploadStatus::Idle);
    use_context_provider(|| upload_status);
    let handle_keydown = use_app_keydown(drag_state);
    ShellModel { handle_keydown }
}
