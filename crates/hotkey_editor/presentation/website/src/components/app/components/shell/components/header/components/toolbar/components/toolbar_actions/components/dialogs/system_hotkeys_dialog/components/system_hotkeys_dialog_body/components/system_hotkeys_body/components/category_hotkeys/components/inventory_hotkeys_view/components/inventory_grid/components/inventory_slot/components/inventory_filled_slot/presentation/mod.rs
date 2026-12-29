use crate::services::browser_page::{resolve_event_element, resolve_ancestor, request_animation_frame};
use std::collections::BTreeMap;
use hotkey_editor_application::system_hotkey::slot::SlotGroup;
use hotkey_editor_application::system_hotkey::SystemHotkeySlot;
use super::model::InventoryFilledSlotModel;
use crate::components::app::components::shell::components::header::components::toolbar::components::toolbar_actions::components::dialogs::system_hotkeys_dialog::components::system_hotkeys_dialog_body::components::system_hotkeys_body::components::category_hotkeys::components::inventory_hotkeys_view::components::inventory_grid::{DRAG_MOVEMENT, DRAG_MOVEMENT_THRESHOLD_PIXELS, DRAG_ANIMATION_FRAME_CLOSURE, DRAG_ANIMATION_FRAME_HANDLE, DragMovePoint, DragOrigin, DragAnimationFrameClosure, InventoryDragFollower, InventoryDragSource, LATEST_DRAG_MOVE, PENDING_INVENTORY_DRAG, PendingInventoryDrag, CLICK_SUPPRESSION_STATE, cancel_drag_animation_frame, flush_drag_move};
use crate::components::app::components::shell::components::header::components::toolbar::components::toolbar_actions::components::dialogs::system_hotkeys_dialog::components::system_hotkeys_dialog_body::components::system_hotkeys_body::components::category_hotkeys::components::hotkey_slot::SystemSlotState;
use crate::components::app::components::shell::components::header::components::toolbar::components::toolbar_actions::components::dialogs::system_hotkeys_dialog::state::use_system_hotkeys_dialog_state;
use crate::components::app::components::shell::components::tooltip::TooltipPosition;
use crate::services::custom_keys::context::use_custom_keys_service;
use hotkey_editor_application::custom_keys::query::slot_binding::SlotBinding;
use dioxus::html::input_data::MouseButton;
use dioxus::html::point_interaction::PointerInteraction;
use dioxus::prelude::{Event, EventHandler, MouseEvent, PointerData, ReadableExt, Signal, WritableExt};
use dioxus::web::WebEventExt;
use std::cell::Cell;
use hotkey_editor_application::key::KeyCode;
use hotkey_editor_application::identity::ObjectIdentity;
use wasm_bindgen::closure::Closure;
use domain_driven_design_application::presentation::Presentation;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::layer::Layer;

pub(super) struct InventoryFilledSlotView {
    pub(super) state: SystemSlotState,
    pub(super) drag_state: bool,
    pub(super) slot_label: String,
    pub(super) key_label: String,
    pub(super) conflict_title: String,
    pub(super) conflict_state: bool,
    pub(super) edit_state: bool,
    pub(super) current_code: KeyCode,
    pub(super) picker_conflicts: BTreeMap<KeyCode, Vec<String>>,
}

pub(super) struct InventoryFilledSlotInputs<'frame> {
    pub(super) props: &'frame InventoryFilledSlotModel,
    pub(super) binding: &'frame SlotBinding,
    pub(super) editing_section: Signal<Option<ObjectIdentity>>,
}

impl From<InventoryFilledSlotInputs<'_>> for InventoryFilledSlotView {
    fn from(inputs: InventoryFilledSlotInputs<'_>) -> Self {
        let InventoryFilledSlotInputs {
            props,
            binding,
            editing_section,
        } = inputs;
        let dragging_source = props.dragging_source;
        let drop_target = props.drop_target;
        let section_identity = props.section_identity;
        let slot_index = props.slot_index;
        let conflict_state = !binding.colliding_names.is_empty();
        let conflict_title = if conflict_state {
            let name_text = binding.colliding_names.join(", ");
            format!("Also used by {name_text}")
        } else {
            String::new()
        };
        let picker_conflicts = binding.key_conflicts.clone();
        let edit_state = *editing_section.read() == Some(section_identity);
        let drag_state = dragging_source
            .read()
            .as_ref()
            .map(|source| source.section_identity == section_identity)
            .unwrap_or(false);
        let drop_target_state = *drop_target.read() == Some(section_identity);
        let state = if conflict_state {
            SystemSlotState::Conflict
        } else if edit_state || drop_target_state {
            SystemSlotState::HighlightState
        } else {
            SystemSlotState::Idleness
        };
        let key_label = if edit_state {
            String::from("…")
        } else {
            binding.label.to_string()
        };
        let slot_label = SystemHotkeySlot::resolve_group(SlotGroup::Inventory)
            .get(slot_index)
            .map(|slot| slot.label().to_string())
            .unwrap_or_default();
        let current_code = binding.key_code;
        Self {
            state,
            drag_state,
            slot_label,
            key_label,
            conflict_title,
            conflict_state,
            edit_state,
            current_code,
            picker_conflicts,
        }
    }
}

pub(super) struct InventoryFilledSlotPresentation {
    pub(super) state: SystemSlotState,
    pub(super) drag_state: bool,
    pub(super) slot_label: String,
    pub(super) key_label: String,
    pub(super) tooltip_text: String,
    pub(super) tooltip_position: TooltipPosition,
    pub(super) conflict: bool,
    pub(super) edit_state: bool,
    pub(super) title: String,
    pub(super) current_code: KeyCode,
    pub(super) conflicts: BTreeMap<KeyCode, Vec<String>>,
    pub(super) open_state: bool,
    pub(super) pointerdown_handler: EventHandler<Event<PointerData>>,
    pub(super) pointer_move_handler: EventHandler<Event<PointerData>>,
    pub(super) pointer_up_handler: EventHandler<Event<PointerData>>,
    pub(super) pointer_cancellation_handler: EventHandler<Event<PointerData>>,
    pub(super) click_handler: EventHandler<MouseEvent>,
    pub(super) pick_handler: EventHandler<KeyCode>,
    pub(super) close_handler: EventHandler<()>,
}

struct InventoryDrag {
    pointerdown_handler: EventHandler<Event<PointerData>>,
    pointer_move_handler: EventHandler<Event<PointerData>>,
    pointer_up_handler: EventHandler<Event<PointerData>>,
    pointer_cancellation_handler: EventHandler<Event<PointerData>>,
}

struct InventoryEdit {
    click_handler: EventHandler<MouseEvent>,
    pick_handler: EventHandler<KeyCode>,
    close_handler: EventHandler<()>,
}

fn use_inventory_drag(props: &InventoryFilledSlotModel, drag_label: String) -> InventoryDrag {
    let custom_keys_service = use_custom_keys_service();
    let mut dragging_source = props.dragging_source;
    let mut drop_target = props.drop_target;
    let mut drag_follower = props.drag_follower;
    let pressed_section_identity = props.section_identity;
    let moved_section_identity = props.section_identity;
    let released_section_identity = props.section_identity;
    let pointerdown_handler = EventHandler::new(move |event: Event<PointerData>| {
        if event.data().trigger_button() != Some(MouseButton::Primary) {
            return;
        }
        let web_event = event.data().as_web_event();
        let pointer_type = web_event.pointer_type();
        if pointer_type == "touch" || pointer_type == "pen" {
            return;
        }
        let target_element = resolve_event_element(&web_event);
        let cell_element = resolve_ancestor(&target_element, ".inventory-filled-slot")
            .expect("the slot takes the event");
        let cell_rectangle = cell_element.get_bounding_client_rect();
        let cursor_horizontal_position = f64::from(web_event.client_x());
        let cursor_vertical_position = f64::from(web_event.client_y());
        let horizontal_click_offset = cursor_horizontal_position - cell_rectangle.left();
        let vertical_click_offset = cursor_vertical_position - cell_rectangle.top();
        let pointer_identity = web_event.pointer_id();
        let origin = DragOrigin {
            cursor_horizontal_position,
            cursor_vertical_position,
        };
        DRAG_MOVEMENT.with(|cell: &Cell<bool>| cell.set(false));
        let drag_draft = PendingInventoryDrag {
            origin,
            section_identity: pressed_section_identity,
            label: drag_label.clone(),
            horizontal_click_offset,
            vertical_click_offset,
            width: cell_rectangle.width(),
            height: cell_rectangle.height(),
            cell_element,
            pointer_identity,
        };
        PENDING_INVENTORY_DRAG.with(|cell| *cell.borrow_mut() = Some(drag_draft));
    });
    let pointer_move_handler = EventHandler::new(move |event: Event<PointerData>| {
        let drag_draft = PENDING_INVENTORY_DRAG.with(|cell| cell.borrow_mut().take());
        if drag_draft.is_none() && dragging_source.read().is_none() {
            return;
        }
        let web_event = event.data().as_web_event();
        let cursor_horizontal_position = f64::from(web_event.client_x());
        let cursor_vertical_position = f64::from(web_event.client_y());
        if let Some(drag_draft) = drag_draft {
            let origin = drag_draft.origin;
            let horizontal_delta = cursor_horizontal_position - origin.cursor_horizontal_position;
            let vertical_delta = cursor_vertical_position - origin.cursor_vertical_position;
            let square_distance = horizontal_delta * horizontal_delta
                + vertical_delta * vertical_delta;
            let square_threshold = DRAG_MOVEMENT_THRESHOLD_PIXELS * DRAG_MOVEMENT_THRESHOLD_PIXELS;
            if square_distance <= square_threshold {
                PENDING_INVENTORY_DRAG.with(|cell| *cell.borrow_mut() = Some(drag_draft));
                return;
            }
            let capture = drag_draft
                .cell_element
                .set_pointer_capture(drag_draft.pointer_identity);
            if capture.is_err() {
                return;
            }
            DRAG_MOVEMENT.with(|cell: &Cell<bool>| cell.set(true));
            let drag_source = InventoryDragSource {
                section_identity: drag_draft.section_identity,
            };
            dragging_source.set(Some(drag_source));
            drop_target.set(None);
            let follower = InventoryDragFollower {
                section_identity: drag_draft.section_identity,
                label: drag_draft.label,
                horizontal_click_offset: drag_draft.horizontal_click_offset,
                vertical_click_offset: drag_draft.vertical_click_offset,
                cursor_horizontal_position,
                cursor_vertical_position,
                width: drag_draft.width,
                height: drag_draft.height,
            };
            drag_follower.set(Some(follower));
        }
        let point = DragMovePoint {
            horizontal_client_position: cursor_horizontal_position,
            vertical_client_position: cursor_vertical_position,
        };
        LATEST_DRAG_MOVE.with(|cell| cell.set(Some(point)));
        let frame_request_state = DRAG_ANIMATION_FRAME_HANDLE.with(|cell| cell.get().is_some());
        if frame_request_state {
            return;
        }
        let flushed_section_identity = moved_section_identity;
        let closure: DragAnimationFrameClosure = Closure::new(move |_timestamp: f64| {
            DRAG_ANIMATION_FRAME_HANDLE.with(|cell| cell.set(None));
            flush_drag_move(drop_target, drag_follower, flushed_section_identity);
        });
        let handle = request_animation_frame(&closure);
        DRAG_ANIMATION_FRAME_HANDLE.with(|cell| cell.set(Some(handle)));
        DRAG_ANIMATION_FRAME_CLOSURE.with(|cell| *cell.borrow_mut() = Some(closure));
    });
    let pointer_up_handler = EventHandler::new(move |_event: Event<PointerData>| {
        flush_drag_move(drop_target, drag_follower, released_section_identity);
        cancel_drag_animation_frame();
        let drop_clone = *drop_target.read();
        let mut swap_state = false;
        if let Some(target_identity) = drop_clone
            && target_identity != released_section_identity
        {
            custom_keys_service.swap_system_bindings(released_section_identity, target_identity);
            swap_state = true;
        }
        let movement = DRAG_MOVEMENT.with(|cell: &Cell<bool>| cell.replace(false));
        PENDING_INVENTORY_DRAG.with(|cell| *cell.borrow_mut() = None);
        if movement || swap_state {
            CLICK_SUPPRESSION_STATE.with(|cell: &Cell<bool>| cell.set(true));
        }
        dragging_source.set(None);
        drop_target.set(None);
        drag_follower.set(None);
    });
    let pointer_cancellation_handler = EventHandler::new(move |_event: Event<PointerData>| {
        cancel_drag_animation_frame();
        DRAG_MOVEMENT.with(|cell: &Cell<bool>| cell.set(false));
        PENDING_INVENTORY_DRAG.with(|cell| *cell.borrow_mut() = None);
        dragging_source.set(None);
        drop_target.set(None);
        drag_follower.set(None);
    });
    InventoryDrag {
        pointerdown_handler,
        pointer_move_handler,
        pointer_up_handler,
        pointer_cancellation_handler,
    }
}

fn use_inventory_edit(
    props: &InventoryFilledSlotModel,
    editing_section: Signal<Option<ObjectIdentity>>,
) -> InventoryEdit {
    let custom_keys_service = use_custom_keys_service();
    let mut editing_section = editing_section;
    let clicked_section_identity = props.section_identity;
    let picked_section_identity = props.section_identity;
    let click_handler = EventHandler::new(move |_event: MouseEvent| {
        if CLICK_SUPPRESSION_STATE.with(|cell: &Cell<bool>| cell.replace(false)) {
            return;
        }
        editing_section.set(Some(clicked_section_identity));
    });
    let pick_handler = EventHandler::new(move |code: KeyCode| {
        custom_keys_service.set_system_hotkey(picked_section_identity, code);
        editing_section.set(None);
    });
    let close_handler = EventHandler::new(move |_event: ()| editing_section.set(None));
    InventoryEdit {
        click_handler,
        pick_handler,
        close_handler,
    }
}

pub(super) fn use_inventory_filled_slot(
    props: &InventoryFilledSlotModel,
) -> InventoryFilledSlotPresentation {
    let custom_keys_service = use_custom_keys_service();
    let dialog_state = use_system_hotkeys_dialog_state();
    let editing_section = dialog_state.editing_section();
    let binding = custom_keys_service.slot_binding(props.section_identity);
    let view_inputs = InventoryFilledSlotInputs {
        props,
        binding: &binding,
        editing_section,
    };
    let view = InventoryFilledSlotView::from(view_inputs);
    let drag_label = view.key_label.clone();
    let drag = use_inventory_drag(props, drag_label);
    let override_edit = use_inventory_edit(props, editing_section);
    let tooltip_position = TooltipPosition::TopSide;
    let title = String::from("Pick a hotkey");
    let open_state = true;
    InventoryFilledSlotPresentation {
        state: view.state,
        drag_state: view.drag_state,
        slot_label: view.slot_label,
        key_label: view.key_label,
        tooltip_text: view.conflict_title,
        tooltip_position,
        conflict: view.conflict_state,
        edit_state: view.edit_state,
        title,
        current_code: view.current_code,
        conflicts: view.picker_conflicts,
        open_state,
        pointerdown_handler: drag.pointerdown_handler,
        pointer_move_handler: drag.pointer_move_handler,
        pointer_up_handler: drag.pointer_up_handler,
        pointer_cancellation_handler: drag.pointer_cancellation_handler,
        click_handler: override_edit.click_handler,
        pick_handler: override_edit.pick_handler,
        close_handler: override_edit.close_handler,
    }
}

impl Layer for InventoryDrag {
    type Layer = PresentationLayer;
}

impl Presentation for InventoryDrag {
    type Model = InventoryFilledSlotModel;
}
