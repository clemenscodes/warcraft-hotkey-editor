use crate::services::collision_selection::CollisionSelection;
use crate::services::navigation::app_view::{AppView, CollisionKind};
use crate::services::navigation::editor_navigation::DecodedEditorNavigation;
use crate::services::navigation::navigation_command::{NavigationCommand, NavigationHistoryMode};
use crate::services::navigation::navigation_snapshot::NavigationSnapshot;
use crate::services::navigation::search_session::SearchSession;
use crate::services::resolve_selection::ResolveSelection;
use dioxus::prelude::{Callback, ReadableExt, Signal, WritableExt, spawn};
use hotkey_editor_application::game_reference::GameReference;
use keybind_core_slot::SlotIdentity;
use warcraft_application::unit::default_unit::{DefaultUnit, DefaultUnitQuery};
use warcraft_application::unit::filter::mode_selection::ModeSelection;
use warcraft_core_identity::ObjectIdentity;
use warcraft_core_race::Race;
use warcraft_core_unit::UnitMode;

#[derive(Clone, Copy, PartialEq)]
pub struct EditorNavigationSignals {
    current_view: Signal<AppView>,
    active_race: Signal<Race>,
    unit_modes: Signal<ModeSelection>,
    selected_unit_id: Signal<Option<ObjectIdentity>>,
    search_query: Signal<String>,
}

impl
    From<(
        Signal<AppView>,
        Signal<Race>,
        Signal<ModeSelection>,
        Signal<Option<ObjectIdentity>>,
        Signal<String>,
    )> for EditorNavigationSignals
{
    fn from(
        (current_view, active_race, unit_modes, selected_unit_id, search_query): (
            Signal<AppView>,
            Signal<Race>,
            Signal<ModeSelection>,
            Signal<Option<ObjectIdentity>>,
            Signal<String>,
        ),
    ) -> Self {
        Self {
            current_view,
            active_race,
            unit_modes,
            selected_unit_id,
            search_query,
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
pub struct ViewNavigationContext {
    current_view: Signal<AppView>,
    active_race: Signal<Race>,
    unit_modes: Signal<ModeSelection>,
    selected_unit_id: Signal<Option<ObjectIdentity>>,
    search_query: Signal<String>,
    collision_selection: CollisionSelection,
    resolve_selection: ResolveSelection,
    search_session: SearchSession,
    dispatch: Callback<NavigationCommand>,
    game_reference: Signal<GameReference>,
}

impl
    From<(
        EditorNavigationSignals,
        CollisionSelection,
        ResolveSelection,
        SearchSession,
        Callback<NavigationCommand>,
        Signal<GameReference>,
    )> for ViewNavigationContext
{
    fn from(
        (editor, collision_selection, resolve_selection, search_session, dispatch, game_reference): (
            EditorNavigationSignals,
            CollisionSelection,
            ResolveSelection,
            SearchSession,
            Callback<NavigationCommand>,
            Signal<GameReference>,
        ),
    ) -> Self {
        let EditorNavigationSignals {
            current_view,
            active_race,
            unit_modes,
            selected_unit_id,
            search_query,
        } = editor;
        Self {
            current_view,
            active_race,
            unit_modes,
            selected_unit_id,
            search_query,
            collision_selection,
            resolve_selection,
            search_session,
            dispatch,
            game_reference,
        }
    }
}

impl ViewNavigationContext {
    pub fn current_view(&self) -> Signal<AppView> {
        self.current_view
    }

    pub fn active_race(&self) -> Signal<Race> {
        self.active_race
    }

    pub fn unit_modes(&self) -> Signal<ModeSelection> {
        self.unit_modes
    }

    pub fn selected_unit_id(&self) -> Signal<Option<ObjectIdentity>> {
        self.selected_unit_id
    }

    pub fn search_query(&self) -> Signal<String> {
        self.search_query
    }

    fn snapshot(&self, view: AppView) -> NavigationSnapshot {
        match view {
            AppView::Editor => {
                let race = *self.active_race.peek();
                let unit_modes = *self.unit_modes.peek();
                let selected_unit_id = *self.selected_unit_id.peek();
                let search_query = self.search_query.peek().clone();
                let navigation = DecodedEditorNavigation::from((
                    race,
                    unit_modes,
                    selected_unit_id,
                    search_query,
                ));
                NavigationSnapshot::Editor(navigation)
            }
            AppView::Collisions { kind } => {
                let selection = self.collision_entry_signal(kind);
                let entry = selection.peek().clone();
                NavigationSnapshot::Collisions { kind, entry }
            }
            AppView::Resolve => {
                let selection = self.resolve_selection.selected_move_category();
                let entry = selection.peek().clone();
                NavigationSnapshot::Resolve { entry }
            }
        }
    }

    fn collision_entry_signal(&self, kind: CollisionKind) -> Signal<Option<String>> {
        match kind {
            CollisionKind::Positions => self.collision_selection.selected_island(),
            CollisionKind::Hotkeys => self.collision_selection.selected_hotkey_unit(),
            CollisionKind::UnitPositions => self.collision_selection.selected_unit_position(),
        }
    }

    fn push(&self, snapshot: NavigationSnapshot) {
        self.adopt(&snapshot);
        let command = NavigationCommand::from((snapshot, NavigationHistoryMode::Push));
        self.dispatch.call(command);
    }

    fn replace(&self, snapshot: NavigationSnapshot) {
        self.adopt(&snapshot);
        let command = NavigationCommand::from((snapshot, NavigationHistoryMode::Replace));
        self.dispatch.call(command);
    }

    fn adopt(&self, snapshot: &NavigationSnapshot) {
        if let NavigationSnapshot::Editor(navigation) = snapshot {
            self.restore(AppView::Editor, navigation);
        }
    }

    pub fn apply(self, target: AppView) {
        if target == *self.current_view.peek() {
            return;
        }
        let snapshot = self.snapshot(target);
        self.push(snapshot);
    }

    fn maybe_default_unit(&self, race: Race, unit_modes: ModeSelection) -> Option<ObjectIdentity> {
        let game_reference = self.game_reference.peek();
        let default_query = DefaultUnitQuery::from((race, unit_modes));
        let default_unit = DefaultUnit::from((game_reference.catalog(), default_query));
        default_unit.maybe_entry().map(|entry| entry.identity())
    }

    pub fn select_race(self, race: Race, mut selected_slot: Signal<Option<SlotIdentity>>) {
        selected_slot.set(None);
        let unit_modes = *self.unit_modes.peek();
        let next_unit = self.maybe_default_unit(race, unit_modes);
        let search_query = self.search_query.peek().clone();
        let navigation = DecodedEditorNavigation::from((race, unit_modes, next_unit, search_query));
        let snapshot = NavigationSnapshot::Editor(navigation);
        self.push(snapshot);
    }

    pub fn toggle_mode(self, mode: UnitMode, mut selected_slot: Signal<Option<SlotIdentity>>) {
        selected_slot.set(None);
        let race = *self.active_race.peek();
        let current_modes = *self.unit_modes.peek();
        let next_modes = current_modes.toggle_mode(mode);
        if next_modes == current_modes {
            return;
        }
        let next_unit = self.maybe_default_unit(race, next_modes);
        let search_query = self.search_query.peek().clone();
        let navigation = DecodedEditorNavigation::from((race, next_modes, next_unit, search_query));
        let snapshot = NavigationSnapshot::Editor(navigation);
        self.push(snapshot);
    }

    pub fn set_unit_modes(
        self,
        next_modes: ModeSelection,
        mut selected_slot: Signal<Option<SlotIdentity>>,
    ) {
        selected_slot.set(None);
        let current_modes = *self.unit_modes.peek();
        if next_modes == current_modes {
            return;
        }
        let race = *self.active_race.peek();
        let next_unit = self.maybe_default_unit(race, next_modes);
        let search_query = self.search_query.peek().clone();
        let navigation = DecodedEditorNavigation::from((race, next_modes, next_unit, search_query));
        let snapshot = NavigationSnapshot::Editor(navigation);
        self.push(snapshot);
    }

    pub fn open_unit(self, unit_id: ObjectIdentity) {
        let game_reference = self.game_reference.peek().clone();
        let object = game_reference.catalog().maybe_object(unit_id);
        let object_race = object.and_then(|object| object.maybe_race());
        let race = object_race.unwrap_or(*self.active_race.peek());
        let present_modes = *self.unit_modes.peek();
        let definition = object.and_then(|object| object.definition().maybe_unit());
        let missing_mode = definition
            .map(|definition| definition.mode())
            .filter(|unit_mode| !present_modes.has_mode(*unit_mode));
        let unit_modes = match missing_mode {
            Some(unit_mode) => present_modes.toggle_mode(unit_mode),
            None => present_modes,
        };
        let search_query = self.search_query.peek().clone();
        let selected_unit = Some(unit_id);
        let navigation =
            DecodedEditorNavigation::from((race, unit_modes, selected_unit, search_query));
        let snapshot = NavigationSnapshot::Editor(navigation);
        self.push(snapshot);
    }

    pub fn select_unit(self, unit_id: ObjectIdentity) {
        let race = *self.active_race.peek();
        let unit_modes = *self.unit_modes.peek();
        let search_query = self.search_query.peek().clone();
        let selected_unit = Some(unit_id);
        let navigation =
            DecodedEditorNavigation::from((race, unit_modes, selected_unit, search_query));
        let snapshot = NavigationSnapshot::Editor(navigation);
        self.push(snapshot);
    }

    pub fn select_collision_entry(self, entry: String) {
        let AppView::Collisions { kind } = *self.current_view.peek() else {
            return;
        };
        let selected_entry = Some(entry);
        let snapshot = NavigationSnapshot::Collisions {
            kind,
            entry: selected_entry,
        };
        self.replace(snapshot);
    }

    pub fn select_move_category(self, slug: String) {
        let selected_entry = Some(slug);
        let snapshot = NavigationSnapshot::Resolve {
            entry: selected_entry,
        };
        self.replace(snapshot);
    }

    pub fn set_search_query(self, value: String) {
        let race = *self.active_race.peek();
        let unit_modes = *self.unit_modes.peek();
        let selected_unit_id = *self.selected_unit_id.peek();
        let navigation = DecodedEditorNavigation::from((race, unit_modes, selected_unit_id, value));
        let snapshot = NavigationSnapshot::Editor(navigation);
        let mut session_active = self.search_session.active();
        let mut session_generation = self.search_session.generation();
        let session_was_open = *session_active.peek();
        if session_was_open {
            self.replace(snapshot);
        } else {
            self.push(snapshot);
            session_active.set(true);
        }
        let next_generation = session_generation.peek().wrapping_add(1);
        session_generation.set(next_generation);
        spawn(async move {
            gloo_timers::future::TimeoutFuture::new(500).await;
            if *session_generation.peek() == next_generation {
                session_active.set(false);
            }
        });
    }

    pub fn restore_view(self, view: AppView) {
        let mut current_view = self.current_view;
        if *current_view.peek() != view {
            current_view.set(view);
        }
    }

    pub fn restore(self, view: AppView, navigation: &DecodedEditorNavigation) {
        self.restore_view(view);
        let mut active_race = self.active_race;
        if *active_race.peek() != navigation.race() {
            active_race.set(navigation.race());
        }
        let mut unit_modes = self.unit_modes;
        if *unit_modes.peek() != navigation.unit_modes() {
            unit_modes.set(navigation.unit_modes());
        }
        let mut selected_unit_id = self.selected_unit_id;
        if *selected_unit_id.peek() != navigation.selected_unit_id() {
            selected_unit_id.set(navigation.selected_unit_id());
        }
        let mut search_query = self.search_query;
        if *search_query.peek() != navigation.search_query() {
            search_query.set(navigation.search_query().to_owned());
        }
    }
}
