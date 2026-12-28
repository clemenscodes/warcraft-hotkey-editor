use dioxus::prelude::{Callback, EventHandler, ReadableExt, Signal, WritableExt};
use domain_driven_design_core::command::SynchronousCommandHandler;
use std::ops::Range;
use std::rc::Rc;
use toast_application::announcement::Announcement;
use toast_application::announcement::lifetime::Lifetime;
use toast_application::announcement::status::Status;
use toast_application::announcer::Announcer;
use toast_infrastructure_queue_store_dioxus::QueueStore;

use keybind_application::grid::GridBehavior;
use keybind_core_custom_keys::CustomKeys;
use keybind_core_layout::GridLayout;
use keybind_core_slot::SlotIdentity;
use warcraft_core_grid::Coordinate;
use warcraft_core_identity::ObjectIdentity;

use crate::services::custom_keys::service::CustomKeysService;
use hotkey_editor_application::custom_keys::command::slot_move::SlotMove;
use hotkey_editor_application::game_reference::GameReference;
use keybind_application::grid::drop::{DropDecision, DropQuery};
use keybind_core_modification::hotkey::HotkeyPolicy;
use keybind_core_modification::movement::DisplacementPolicy;
use std::sync::Arc;

pub(super) fn resolve_occupant(
    behavior: GridBehavior,
    loaded_keys: Signal<CustomKeys>,
    slot_identities: &[SlotIdentity],
    coordinate: Coordinate,
) -> Option<SlotIdentity> {
    let file = loaded_keys.peek();
    file.maybe_slot(slot_identities, behavior.card_context(), coordinate)
}

pub(super) struct SelectHandlerArguments {
    pub(super) behavior: GridBehavior,
    pub(super) loaded_keys: Signal<CustomKeys>,
    pub(super) selected_slot: Signal<Option<SlotIdentity>>,
    pub(super) selected_unit: Signal<Option<ObjectIdentity>>,
    pub(super) host_unit_identity: ObjectIdentity,
    pub(super) research_selection: Signal<bool>,
    pub(super) uproot_selection: Signal<bool>,
    pub(super) slot_identities: Rc<[SlotIdentity]>,
}

pub(super) fn select_handler(arguments: SelectHandlerArguments) -> EventHandler<Coordinate> {
    let SelectHandlerArguments {
        behavior,
        loaded_keys,
        mut selected_slot,
        mut selected_unit,
        host_unit_identity,
        mut research_selection,
        mut uproot_selection,
        slot_identities,
    } = arguments;
    EventHandler::new(move |coordinate: Coordinate| {
        let occupant = resolve_occupant(behavior, loaded_keys, &slot_identities, coordinate);
        selected_slot.set(occupant);
        selected_unit.set(Some(host_unit_identity));
        research_selection.set(behavior == GridBehavior::ResearchMenu);
        uproot_selection.set(behavior == GridBehavior::AlternateForm);
    })
}

pub(super) struct ActivateHandlerArguments {
    pub(super) behavior: GridBehavior,
    pub(super) loaded_keys: Signal<CustomKeys>,
    pub(super) selected_slot: Signal<Option<SlotIdentity>>,
    pub(super) selected_unit: Signal<Option<ObjectIdentity>>,
    pub(super) host_unit_identity: ObjectIdentity,
    pub(super) research_selection: Signal<bool>,
    pub(super) uproot_selection: Signal<bool>,
    pub(super) hotkey_assign_request: Signal<bool>,
    pub(super) slot_identities: Rc<[SlotIdentity]>,
}

pub(super) fn activate_handler(arguments: ActivateHandlerArguments) -> EventHandler<Coordinate> {
    let ActivateHandlerArguments {
        behavior,
        loaded_keys,
        mut selected_slot,
        mut selected_unit,
        host_unit_identity,
        mut research_selection,
        mut uproot_selection,
        mut hotkey_assign_request,
        slot_identities,
    } = arguments;
    EventHandler::new(move |coordinate: Coordinate| {
        let occupant = resolve_occupant(behavior, loaded_keys, &slot_identities, coordinate);
        let Some(slot) = occupant else {
            return;
        };
        selected_slot.set(Some(slot));
        selected_unit.set(Some(host_unit_identity));
        research_selection.set(behavior == GridBehavior::ResearchMenu);
        uproot_selection.set(behavior == GridBehavior::AlternateForm);
        hotkey_assign_request.set(true);
    })
}

pub(super) struct MoveHandlerArguments {
    pub(super) behavior: GridBehavior,
    pub(super) loaded_keys: Signal<CustomKeys>,
    pub(super) custom_keys_service: CustomKeysService,
    pub(super) grid_layout: Signal<GridLayout>,
    pub(super) selected_slot: Signal<Option<SlotIdentity>>,
    pub(super) selected_unit: Signal<Option<ObjectIdentity>>,
    pub(super) host_unit_identity: ObjectIdentity,
    pub(super) hotkey_update_state: Signal<bool>,
    pub(super) swap_restriction: bool,
    pub(super) slot_identities: Rc<[SlotIdentity]>,
    pub(super) announcer: Announcer<QueueStore>,
}

pub(super) fn compose_move_handler(
    arguments: MoveHandlerArguments,
) -> EventHandler<Range<Coordinate>> {
    let MoveHandlerArguments {
        behavior,
        loaded_keys,
        custom_keys_service,
        grid_layout,
        mut selected_slot,
        mut selected_unit,
        host_unit_identity,
        hotkey_update_state,
        swap_restriction,
        slot_identities,
        announcer,
    } = arguments;
    EventHandler::new(move |grid_move: Range<Coordinate>| {
        let moving_slot = resolve_occupant(
            behavior,
            loaded_keys,
            &slot_identities,
            grid_move.start,
        );
        let moving_slot = moving_slot.expect("a dragged tile has an ability");
        let game_reference = custom_keys_service.game_reference();
        let blocker_name = maybe_blocker_name(
            &game_reference,
            behavior,
            loaded_keys,
            &slot_identities,
            &grid_move,
        );
        if let Some(blocker_name) = blocker_name {
            let message = format!("Slot reserved for {blocker_name}'s off-state");
            let description = String::from("Reassign it via the hotkey override first.");
            let announcement = Announcement::from((
                Status::Warning,
                message,
                Some(description),
                Lifetime::default(),
            ));
            announcer.dispatch_command(announcement);
            selected_slot.set(Some(moving_slot));
            selected_unit.set(Some(host_unit_identity));
            return;
        }
        let assign_moved_hotkey = *hotkey_update_state.read();
        let layout_snapshot = *grid_layout.read();
        let displacement_policy = if swap_restriction {
            DisplacementPolicy::Obstruction
        } else {
            DisplacementPolicy::Swap
        };
        let hotkey_policy = if assign_moved_hotkey {
            HotkeyPolicy::GridLetter
        } else {
            HotkeyPolicy::Constancy
        };
        let slot_move = SlotMove::from((
            game_reference,
            layout_snapshot,
            Arc::from(&*slot_identities),
            moving_slot,
            grid_move.end,
            behavior,
        ));
        let slot_move = slot_move.set_displacement_policy(displacement_policy);
        custom_keys_service.move_slot(slot_move.set_hotkey_policy(hotkey_policy));
        selected_slot.set(Some(moving_slot));
        selected_unit.set(Some(host_unit_identity));
    })
}

fn maybe_blocker_name(
    game_reference: &GameReference,
    behavior: GridBehavior,
    loaded_keys: Signal<CustomKeys>,
    slot_identities: &[SlotIdentity],
    grid_move: &Range<Coordinate>,
) -> Option<String> {
    let custom_keys = loaded_keys.peek();
    let drop_query = DropQuery::from((
        &*custom_keys,
        slot_identities,
        behavior,
        grid_move.start,
        grid_move.end,
    ));
    match DropDecision::from((game_reference.catalog(), drop_query)) {
        DropDecision::Obstruction { ability_name } => Some(ability_name),
        DropDecision::Permission => None,
    }
}

pub(super) fn compose_drop_obstruction_callback(
    custom_keys_service: CustomKeysService,
    behavior: GridBehavior,
    loaded_keys: Signal<CustomKeys>,
    slot_identities: Rc<[SlotIdentity]>,
) -> Callback<Range<Coordinate>, bool> {
    Callback::new(move |grid_move: Range<Coordinate>| {
        let game_reference = custom_keys_service.game_reference();
        maybe_blocker_name(
            &game_reference,
            behavior,
            loaded_keys,
            &slot_identities,
            &grid_move,
        )
        .is_some()
    })
}
