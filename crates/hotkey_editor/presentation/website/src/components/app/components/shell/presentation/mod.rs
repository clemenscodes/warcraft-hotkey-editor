mod route_snapshot_codec;

use crate::components::app::route::Route;
use crate::services::collision_selection::context::use_collision_selection_provider;
use crate::services::custom_keys::service::CustomKeysService;
use crate::services::drag_state::DragState;
use crate::services::drag_state::context::use_drag_state_provider;
use crate::services::editor::model::EditorModel;
use crate::services::editor::model::use_editor_model_provider;
use crate::services::editor::state::context::use_editor_state_provider;
use crate::services::grid_layout::service::GridLayoutService;
use crate::services::navigation::app_view::AppView;
use crate::services::navigation::app_view::CollisionKind;
use crate::services::navigation::command::{NavigationCommand, NavigationHistoryMode};
use crate::services::navigation::context::use_view_navigation_provider;
use crate::services::navigation::editor_navigation::DecodedEditorNavigation;
use crate::services::navigation::snapshot::NavigationSnapshot;
use crate::services::resolve_selection::context::use_resolve_selection_provider;
use crate::services::undo::UndoHistory;
use crate::services::unit_catalog::context::use_unit_catalog_provider;
use dioxus::prelude::{
    Callback, Event, EventHandler, KeyboardData, KeyboardEvent, ReadableExt, Signal, WritableExt,
    router, use_callback, use_context_provider, use_effect, use_navigator, use_signal,
};
use hotkey_editor_application::custom_keys::KeysText;
use hotkey_editor_application::editor_history::EditorSnapshot;
use hotkey_editor_application::grid::layout::GridLayout;
use hotkey_editor_infrastructure_repository_local_storage::custom_keys::persistence::CustomKeysPersistence;
use hotkey_editor_infrastructure_repository_local_storage::grid_layout::persistence::GridLayoutPersistence;
use hotkey_editor_infrastructure_repository_local_storage::hotkey_preference::HotkeyUpdatePersistence;

#[derive(Clone)]
pub(super) struct RouteBootstrap {
    pub(super) canonical_route: Route,
    pub(super) canonical_state: bool,
    pub(super) view: AppView,
    pub(super) navigation: DecodedEditorNavigation,
    pub(super) selected_island: Option<String>,
    pub(super) selected_hotkey_unit: Option<String>,
    pub(super) selected_unit_position: Option<String>,
    pub(super) selected_move_category: Option<String>,
}

impl From<(&EditorModel, &Route)> for RouteBootstrap {
    fn from((editor_model, initial_route): (&EditorModel, &Route)) -> Self {
        let snapshot = NavigationSnapshot::from((editor_model, initial_route));
        let canonical_route = Route::from(&snapshot);
        let canonical_state = *initial_route != canonical_route;
        let view = match &snapshot {
            NavigationSnapshot::Editor(_) => AppView::Editor,
            NavigationSnapshot::Collisions { kind, .. } => AppView::Collisions { kind: *kind },
            NavigationSnapshot::Resolve { .. } => AppView::Resolve,
        };
        let navigation = match &snapshot {
            NavigationSnapshot::Editor(navigation) => navigation.clone(),
            _ => DecodedEditorNavigation::decode(editor_model, None, None, None, None),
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
            canonical_state,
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
    pub(super) handle_key_press: EventHandler<KeyboardEvent>,
}

fn use_custom_keys_document(
    editor_model: Signal<EditorModel>,
) -> (Signal<KeysText>, CustomKeysService) {
    let loaded_keys = use_signal::<KeysText>(|| {
        let stored_text = CustomKeysPersistence::load();
        let stored_text = KeysText::from(stored_text.unwrap_or_default());
        let keys_text = editor_model.peek().resolve_normal_form(stored_text);
        CustomKeysPersistence::save(keys_text.text());
        keys_text
    });
    use_effect(move || {
        CustomKeysPersistence::save(loaded_keys.read().text());
    });
    let custom_keys_service = CustomKeysService::from((loaded_keys, editor_model));
    use_context_provider(|| custom_keys_service);
    use_context_provider(|| loaded_keys);
    (loaded_keys, custom_keys_service)
}

fn use_grid_layout_document() -> Signal<GridLayout> {
    let grid_layout = use_signal::<GridLayout>(|| {
        GridLayoutPersistence::load().unwrap_or_default()
    });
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
    let hotkey_update_state = use_signal(HotkeyUpdatePersistence::load);
    use_effect(move || {
        let toggle_state = *hotkey_update_state.read();
        HotkeyUpdatePersistence::save(toggle_state);
    });
    hotkey_update_state
}

fn use_editor_history(
    loaded_keys: Signal<KeysText>,
    custom_keys_service: CustomKeysService,
    grid_layout: Signal<GridLayout>,
) {
    let undo_history = UndoHistory::use_history(loaded_keys, custom_keys_service, grid_layout);
    use_context_provider(|| undo_history);
    use_effect(move || {
        undo_history.record(EditorSnapshot {
            keys_text: loaded_keys.read().clone(),
            grid_layout: *grid_layout.read(),
        });
    });
    undo_history.use_keyboard_shortcuts();
    use_effect(move || undo_history.respond_keyboard_request());
}

fn use_route_bootstrap(editor_model: Signal<EditorModel>) -> RouteBootstrap {
    let initial_route = router().current::<Route>();
    let bootstrap = RouteBootstrap::from((&*editor_model.peek(), &initial_route));
    let navigator = use_navigator();
    let canonical_state = bootstrap.canonical_state;
    let canonical_route = bootstrap.canonical_route.clone();
    use_effect(move || {
        let current_route = router().current::<Route>();
        let initial_state = current_route == initial_route;
        if canonical_state && initial_state {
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

fn use_app_key_press(drag_state: DragState) -> EventHandler<KeyboardEvent> {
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
    let editor_model = use_editor_model_provider();
    let (loaded_keys, custom_keys_service) = use_custom_keys_document(editor_model);
    let grid_layout = use_grid_layout_document();
    let hotkey_update_state = use_editor_preferences();
    use_editor_history(loaded_keys, custom_keys_service, grid_layout);
    let bootstrap = use_route_bootstrap(editor_model);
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
        editor_model,
    );
    use_editor_state_provider(hotkey_update_state);
    use_unit_catalog_provider();
    let drag_state = use_drag_state_provider();
    let handle_key_press = use_app_key_press(drag_state);
    ShellModel { handle_key_press }
}
