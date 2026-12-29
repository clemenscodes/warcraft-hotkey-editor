use dioxus::prelude::{Callback, EventHandler, ReadableExt, Signal, WritableExt};
use domain_driven_design_application::command::SynchronousCommandHandler;
use std::ops::Range;
use toast_application::announcement::Announcement;
use toast_application::announcement::lifetime::Lifetime;
use toast_application::announcement::status::Status;
use toast_application::announcer::Announcer;
use toast_infrastructure_queue_store_dioxus::QueueStore;

use hotkey_editor_application::coordinate::Coordinate;
use hotkey_editor_application::grid::GridBehavior;
use hotkey_editor_application::grid::layout::GridLayout;
use hotkey_editor_application::identity::ObjectIdentity;
use hotkey_editor_application::slot::SlotIdentity;

use crate::services::custom_keys::service::CustomKeysService;
use hotkey_editor_application::custom_keys::command::SlotMove;
use hotkey_editor_application::custom_keys::query::{DropQuery, OccupantQuery};
use hotkey_editor_application::grid::DropDecision;
use std::sync::Arc;

pub(super) fn resolve_occupant(
    behavior: GridBehavior,
    custom_keys_service: CustomKeysService,
    slot_identities: &Arc<[SlotIdentity]>,
    coordinate: Coordinate,
) -> Option<SlotIdentity> {
    custom_keys_service.peek_query(OccupantQuery {
        slot_identities: slot_identities.clone(),
        grid_behavior: behavior,
        coordinate,
    })
}

pub(super) struct SelectHandlerArguments {
    pub(super) behavior: GridBehavior,
    pub(super) custom_keys_service: CustomKeysService,
    pub(super) selected_slot: Signal<Option<SlotIdentity>>,
    pub(super) selected_unit: Signal<Option<ObjectIdentity>>,
    pub(super) host_unit_identity: ObjectIdentity,
    pub(super) research_selection: Signal<bool>,
    pub(super) uproot_selection: Signal<bool>,
    pub(super) slot_identities: Arc<[SlotIdentity]>,
}

pub(super) fn select_handler(arguments: SelectHandlerArguments) -> EventHandler<Coordinate> {
    let SelectHandlerArguments {
        behavior,
        custom_keys_service,
        mut selected_slot,
        mut selected_unit,
        host_unit_identity,
        mut research_selection,
        mut uproot_selection,
        slot_identities,
    } = arguments;
    EventHandler::new(move |coordinate: Coordinate| {
        let occupant = resolve_occupant(
            behavior,
            custom_keys_service,
            &slot_identities,
            coordinate,
        );
        selected_slot.set(occupant);
        selected_unit.set(Some(host_unit_identity));
        research_selection.set(behavior == GridBehavior::ResearchMenu);
        uproot_selection.set(behavior == GridBehavior::AlternateForm);
    })
}

pub(super) struct ActivateHandlerArguments {
    pub(super) behavior: GridBehavior,
    pub(super) custom_keys_service: CustomKeysService,
    pub(super) selected_slot: Signal<Option<SlotIdentity>>,
    pub(super) selected_unit: Signal<Option<ObjectIdentity>>,
    pub(super) host_unit_identity: ObjectIdentity,
    pub(super) research_selection: Signal<bool>,
    pub(super) uproot_selection: Signal<bool>,
    pub(super) hotkey_assign_request: Signal<bool>,
    pub(super) slot_identities: Arc<[SlotIdentity]>,
}

pub(super) fn activate_handler(arguments: ActivateHandlerArguments) -> EventHandler<Coordinate> {
    let ActivateHandlerArguments {
        behavior,
        custom_keys_service,
        mut selected_slot,
        mut selected_unit,
        host_unit_identity,
        mut research_selection,
        mut uproot_selection,
        mut hotkey_assign_request,
        slot_identities,
    } = arguments;
    EventHandler::new(move |coordinate: Coordinate| {
        let occupant = resolve_occupant(
            behavior,
            custom_keys_service,
            &slot_identities,
            coordinate,
        );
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
    pub(super) custom_keys_service: CustomKeysService,
    pub(super) grid_layout: Signal<GridLayout>,
    pub(super) selected_slot: Signal<Option<SlotIdentity>>,
    pub(super) selected_unit: Signal<Option<ObjectIdentity>>,
    pub(super) host_unit_identity: ObjectIdentity,
    pub(super) hotkey_update_state: Signal<bool>,
    pub(super) swap_restriction: bool,
    pub(super) slot_identities: Arc<[SlotIdentity]>,
    pub(super) announcer: Announcer<QueueStore>,
}

pub(super) fn compose_move_handler(
    arguments: MoveHandlerArguments,
) -> EventHandler<Range<Coordinate>> {
    let MoveHandlerArguments {
        behavior,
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
            custom_keys_service,
            &slot_identities,
            grid_move.start,
        );
        let moving_slot = moving_slot.expect("a dragged tile has an ability");
        let blocker_name = maybe_blocker_name(
            custom_keys_service,
            behavior,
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
        custom_keys_service.move_slot(SlotMove {
            grid_layout: layout_snapshot,
            slot_identities: slot_identities.clone(),
            source_slot: moving_slot,
            target: grid_move.end,
            grid_behavior: behavior,
            has_displacement: !swap_restriction,
            has_hotkey_update: assign_moved_hotkey,
        });
        selected_slot.set(Some(moving_slot));
        selected_unit.set(Some(host_unit_identity));
    })
}

fn maybe_blocker_name(
    custom_keys_service: CustomKeysService,
    behavior: GridBehavior,
    slot_identities: &Arc<[SlotIdentity]>,
    grid_move: &Range<Coordinate>,
) -> Option<String> {
    let drop_decision = custom_keys_service.peek_query(DropQuery {
        slot_identities: slot_identities.clone(),
        grid_behavior: behavior,
        source: grid_move.start,
        target: grid_move.end,
    });
    match drop_decision {
        DropDecision::Obstruction { ability_name } => Some(ability_name),
        DropDecision::Permission => None,
    }
}

pub(super) fn compose_drop_obstruction_callback(
    custom_keys_service: CustomKeysService,
    behavior: GridBehavior,
    slot_identities: Arc<[SlotIdentity]>,
) -> Callback<Range<Coordinate>, bool> {
    Callback::new(move |grid_move: Range<Coordinate>| {
        maybe_blocker_name(custom_keys_service, behavior, &slot_identities, &grid_move).is_some()
    })
}
