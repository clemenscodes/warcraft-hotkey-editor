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

use crate::services::customkeys::service::CustomKeysService;
use hotkey_editor_application::custom_keys::command::slot_move::SlotMove;
use hotkey_editor_application::game_reference::GameReference;
use keybind_application::grid::drop::{DropDecision, DropQuery};
use keybind_core_modification::hotkey::HotkeyPolicy;
use keybind_core_modification::movement::DisplacementPolicy;
use std::sync::Arc;

pub(super) fn find_occupant(
    behavior: GridBehavior,
    loaded_keys: Signal<Option<CustomKeys>>,
    slot_ids: &[SlotIdentity],
    coordinate: Coordinate,
) -> Option<SlotIdentity> {
    let read_guard = loaded_keys.peek();
    let file = read_guard.as_ref()?;
    file.maybe_slot(slot_ids, behavior.card_context(), coordinate)
}

pub(super) struct SelectHandlerArgs {
    pub(super) behavior: GridBehavior,
    pub(super) loaded_keys: Signal<Option<CustomKeys>>,
    pub(super) selected_slot: Signal<Option<SlotIdentity>>,
    pub(super) selected_unit: Signal<Option<ObjectIdentity>>,
    pub(super) host_unit_id: ObjectIdentity,
    pub(super) selected_from_research: Signal<bool>,
    pub(super) uproot_selection: Signal<bool>,
    pub(super) slot_ids: Rc<[SlotIdentity]>,
}

pub(super) fn select_handler(args: SelectHandlerArgs) -> EventHandler<Coordinate> {
    let SelectHandlerArgs {
        behavior,
        loaded_keys,
        mut selected_slot,
        mut selected_unit,
        host_unit_id,
        mut selected_from_research,
        mut uproot_selection,
        slot_ids,
    } = args;
    EventHandler::new(move |coordinate: Coordinate| {
        let occupant = find_occupant(behavior, loaded_keys, &slot_ids, coordinate);
        selected_slot.set(occupant);
        selected_unit.set(Some(host_unit_id));
        selected_from_research.set(behavior == GridBehavior::ResearchMenu);
        uproot_selection.set(behavior == GridBehavior::AlternateForm);
    })
}

pub(super) struct ActivateHandlerArgs {
    pub(super) behavior: GridBehavior,
    pub(super) loaded_keys: Signal<Option<CustomKeys>>,
    pub(super) selected_slot: Signal<Option<SlotIdentity>>,
    pub(super) selected_unit: Signal<Option<ObjectIdentity>>,
    pub(super) host_unit_id: ObjectIdentity,
    pub(super) selected_from_research: Signal<bool>,
    pub(super) uproot_selection: Signal<bool>,
    pub(super) hotkey_assign_request: Signal<bool>,
    pub(super) slot_ids: Rc<[SlotIdentity]>,
}

pub(super) fn activate_handler(args: ActivateHandlerArgs) -> EventHandler<Coordinate> {
    let ActivateHandlerArgs {
        behavior,
        loaded_keys,
        mut selected_slot,
        mut selected_unit,
        host_unit_id,
        mut selected_from_research,
        mut uproot_selection,
        mut hotkey_assign_request,
        slot_ids,
    } = args;
    EventHandler::new(move |coordinate: Coordinate| {
        let occupant = find_occupant(behavior, loaded_keys, &slot_ids, coordinate);
        let Some(slot) = occupant else {
            return;
        };
        selected_slot.set(Some(slot));
        selected_unit.set(Some(host_unit_id));
        selected_from_research.set(behavior == GridBehavior::ResearchMenu);
        uproot_selection.set(behavior == GridBehavior::AlternateForm);
        hotkey_assign_request.set(true);
    })
}

pub(super) struct MoveHandlerArgs {
    pub(super) behavior: GridBehavior,
    pub(super) loaded_keys: Signal<Option<CustomKeys>>,
    pub(super) custom_keys_service: CustomKeysService,
    pub(super) grid_layout: Signal<GridLayout>,
    pub(super) selected_slot: Signal<Option<SlotIdentity>>,
    pub(super) selected_unit: Signal<Option<ObjectIdentity>>,
    pub(super) host_unit_id: ObjectIdentity,
    pub(super) update_hotkeys_on_move: Signal<bool>,
    pub(super) prevent_swap_on_drop: bool,
    pub(super) slot_ids: Rc<[SlotIdentity]>,
    pub(super) announcer: Announcer<QueueStore>,
}

pub(super) fn move_handler(args: MoveHandlerArgs) -> EventHandler<Range<Coordinate>> {
    let MoveHandlerArgs {
        behavior,
        loaded_keys,
        custom_keys_service,
        grid_layout,
        mut selected_slot,
        mut selected_unit,
        host_unit_id,
        update_hotkeys_on_move,
        prevent_swap_on_drop,
        slot_ids,
        announcer,
    } = args;
    EventHandler::new(move |grid_move: Range<Coordinate>| {
        let moving_slot = find_occupant(behavior, loaded_keys, &slot_ids, grid_move.start);
        let Some(moving_slot) = moving_slot else {
            return;
        };
        let game_reference = custom_keys_service.game_reference();
        let blocker_name = maybe_blocker_name(
            &game_reference,
            behavior,
            loaded_keys,
            &slot_ids,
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
            selected_unit.set(Some(host_unit_id));
            return;
        }
        let assign_hotkey_on_move = *update_hotkeys_on_move.read();
        let layout_snapshot = *grid_layout.read();
        let displacement_policy = if prevent_swap_on_drop {
            DisplacementPolicy::Obstruction
        } else {
            DisplacementPolicy::Swap
        };
        let hotkey_policy = if assign_hotkey_on_move {
            HotkeyPolicy::GridLetter
        } else {
            HotkeyPolicy::Constancy
        };
        let slot_move = SlotMove::from((
            game_reference,
            layout_snapshot,
            Arc::from(&*slot_ids),
            moving_slot,
            grid_move.end,
            behavior,
        ));
        let slot_move = slot_move.set_displacement_policy(displacement_policy);
        custom_keys_service.move_slot(slot_move.set_hotkey_policy(hotkey_policy));
        selected_slot.set(Some(moving_slot));
        selected_unit.set(Some(host_unit_id));
    })
}

fn maybe_blocker_name(
    game_reference: &GameReference,
    behavior: GridBehavior,
    loaded_keys: Signal<Option<CustomKeys>>,
    slot_ids: &[SlotIdentity],
    grid_move: &Range<Coordinate>,
) -> Option<String> {
    let read_guard = loaded_keys.peek();
    let custom_keys = read_guard.as_ref()?;
    let drop_query = DropQuery::from((
        custom_keys,
        slot_ids,
        behavior,
        grid_move.start,
        grid_move.end,
    ));
    match DropDecision::from((game_reference.catalog(), drop_query)) {
        DropDecision::Obstruction { ability_name } => Some(ability_name),
        DropDecision::Permission => None,
    }
}

pub(super) fn drop_obstruction_callback(
    custom_keys_service: CustomKeysService,
    behavior: GridBehavior,
    loaded_keys: Signal<Option<CustomKeys>>,
    slot_ids: Rc<[SlotIdentity]>,
) -> Callback<Range<Coordinate>, bool> {
    Callback::new(move |grid_move: Range<Coordinate>| {
        let game_reference = custom_keys_service.game_reference();
        maybe_blocker_name(
            &game_reference,
            behavior,
            loaded_keys,
            &slot_ids,
            &grid_move,
        )
        .is_some()
    })
}
