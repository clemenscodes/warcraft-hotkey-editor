use super::drag_state::{
    CLICK_SUPPRESSION_STATE, DOUBLE_CLICK_SUPPRESSION_STATE, DRAG_ANIMATION_FRAME_CLOSURE,
    DRAG_ANIMATION_FRAME_HANDLE, DRAG_MOVEMENT, DRAG_MOVEMENT_THRESHOLD_PIXELS,
    DRAG_SOURCE_GRID_ELEMENT, DragAnimationFrameClosure, DragMovePoint, DragOrigin,
    LATEST_DRAG_MOVE, LONG_PRESS_MILLISECONDS, PENDING_DRAG, PendingDragData,
    TOUCH_CANCEL_THRESHOLD_PIXELS, TOUCH_LONG_PRESS_CLOSURE, TOUCH_LONG_PRESS_TIMER_IDENTITY,
    TOUCH_START_STATE, cancel_drag_animation_frame, cancel_long_press, install_scroll_lock,
    remove_scroll_lock, reset,
};
use crate::services::browser_page::{
    compute_neighbor_count, document, request_animation_frame, resolve_ancestor,
    resolve_event_element, window,
};
use crate::services::drag_state::{
    CursorPoint, DragFollower, DragFollowerVisual, DraggingSlot, DropTargetTile, HitTestPoint,
};
use dioxus::html::input_data::MouseButton;
use dioxus::html::point_interaction::PointerInteraction;
use dioxus::prelude::{
    Event, EventHandler, KeyboardData, MouseData, PointerData, ReadableExt, Signal, WritableExt,
};
use dioxus::web::WebEventExt;
use hotkey_editor_application::coordinate::Coordinate;
use hotkey_editor_application::grid::layout::GridLayout;
use std::ops::Range;
use wasm_bindgen::JsCast;
use wasm_bindgen::closure::Closure;

pub(crate) fn key_press(
    select_handler: EventHandler<Coordinate>,
    coordinate: Coordinate,
) -> impl FnMut(Event<KeyboardData>) + 'static {
    move |event: Event<KeyboardData>| {
        let key_value = event.data().key().to_string();
        if key_value == " " || key_value == "Enter" {
            event.prevent_default();
            select_handler.call(coordinate);
        }
    }
}

pub(crate) struct PointerDownArguments {
    pub(crate) drag_permission: bool,
    pub(crate) dragging_slot: Signal<Option<DraggingSlot>>,
    pub(crate) drop_target_tile: Signal<Option<DropTargetTile>>,
    pub(crate) drag_follower: Signal<Option<DragFollower>>,
    pub(crate) visual: Option<DragFollowerVisual>,
    pub(crate) grid_identity: &'static str,
    pub(crate) coordinate: Coordinate,
}

pub(crate) fn compose_pointer_down(
    arguments: PointerDownArguments,
) -> impl FnMut(Event<PointerData>) + 'static {
    let PointerDownArguments {
        drag_permission,
        mut dragging_slot,
        mut drop_target_tile,
        mut drag_follower,
        visual,
        grid_identity,
        coordinate,
    } = arguments;
    move |event: Event<PointerData>| {
        DOUBLE_CLICK_SUPPRESSION_STATE.with(|cell| cell.set(false));
        if !drag_permission {
            return;
        }
        let visual = visual.clone().expect("a movable tile has a visual");
        if event.data().trigger_button() != Some(MouseButton::Primary) {
            return;
        }
        let web_event = event.data().as_web_event();
        let pointer_type = web_event.pointer_type();
        let touch_input = pointer_type == "touch" || pointer_type == "pen";
        if !touch_input && TOUCH_START_STATE.with(|cell| cell.replace(false)) {
            return;
        }
        reset();
        if touch_input {
            TOUCH_START_STATE.with(|cell| cell.set(true));
        }
        dragging_slot.set(None);
        drop_target_tile.set(None);
        drag_follower.set(None);
        let target_element = resolve_event_element(&web_event);
        let tile_element = resolve_ancestor(&target_element, ".grid-editor-tile")
            .expect("the tile takes the event");
        let grid_element = resolve_ancestor(&tile_element, ".editor-grid")
            .expect("a grid contains the tile");
        let tile_rectangle = tile_element.get_bounding_client_rect();
        let cursor_horizontal_position = f64::from(web_event.client_x());
        let cursor_vertical_position = f64::from(web_event.client_y());
        let horizontal_click_offset = cursor_horizontal_position - tile_rectangle.left();
        let vertical_click_offset = cursor_vertical_position - tile_rectangle.top();
        let tile_width = tile_rectangle.width();
        let tile_height = tile_rectangle.height();
        let pointer_identity = web_event.pointer_id();
        let origin = DragOrigin {
            cursor_horizontal_position,
            cursor_vertical_position,
        };
        DRAG_MOVEMENT.with(|cell| cell.set(false));
        let drag_draft = PendingDragData {
            origin,
            grid_identity,
            coordinate,
            visual,
            horizontal_click_offset,
            vertical_click_offset,
            tile_width,
            tile_height,
            tile_element,
            grid_element,
            pointer_identity,
            last_cursor_horizontal_position: cursor_horizontal_position,
            last_cursor_vertical_position: cursor_vertical_position,
            touch_input,
        };
        PENDING_DRAG.with(|cell| *cell.borrow_mut() = Some(drag_draft));
        if touch_input {
            let callback = Closure::once(move || {
                let drag_draft = PENDING_DRAG.with(|cell| cell.borrow_mut().take());
                let drag_draft = drag_draft.expect("a pressed tile waits for its drag");
                let drag_state = start_drag(
                    dragging_slot,
                    drop_target_tile,
                    drag_follower,
                    drag_draft,
                );
                if drag_state {
                    install_scroll_lock();
                }
            });
            let timer_identity = window()
                .set_timeout_with_callback_and_timeout_and_arguments_0(
                    callback.as_ref().unchecked_ref(),
                    LONG_PRESS_MILLISECONDS,
                )
                .expect("the callback is a function");
            TOUCH_LONG_PRESS_TIMER_IDENTITY.with(|cell| cell.set(Some(timer_identity)));
            TOUCH_LONG_PRESS_CLOSURE.with(|cell| *cell.borrow_mut() = Some(callback));
        }
    }
}

fn start_drag(
    mut dragging_slot: Signal<Option<DraggingSlot>>,
    mut drop_target_tile: Signal<Option<DropTargetTile>>,
    mut drag_follower: Signal<Option<DragFollower>>,
    drag_draft: PendingDragData,
) -> bool {
    let capture = drag_draft
        .tile_element
        .set_pointer_capture(drag_draft.pointer_identity);
    if capture.is_err() {
        return false;
    }
    DRAG_MOVEMENT.with(|cell| cell.set(true));
    let grid_element = drag_draft.grid_element;
    DRAG_SOURCE_GRID_ELEMENT.with(|cell| *cell.borrow_mut() = Some(grid_element));
    let grid_identity = drag_draft.grid_identity;
    let coordinate = drag_draft.coordinate;
    dragging_slot.set(Some(DraggingSlot::from((grid_identity, coordinate))));
    drop_target_tile.set(Some(DropTargetTile::from((grid_identity, coordinate))));
    let follower = DragFollower::from((
        drag_draft.visual,
        drag_draft.horizontal_click_offset,
        drag_draft.vertical_click_offset,
        drag_draft.last_cursor_horizontal_position,
        drag_draft.last_cursor_vertical_position,
        drag_draft.tile_width,
        drag_draft.tile_height,
    ));
    drag_follower.set(Some(follower));
    true
}

pub(crate) fn compose_pointer_move(
    dragging_slot: Signal<Option<DraggingSlot>>,
    drop_target_tile: Signal<Option<DropTargetTile>>,
    drag_follower: Signal<Option<DragFollower>>,
    grid_identity: &'static str,
) -> impl FnMut(Event<PointerData>) + 'static {
    move |event: Event<PointerData>| {
        let drag_draft = PENDING_DRAG.with(|cell| cell.borrow_mut().take());
        if drag_draft.is_none() && dragging_slot.read().is_none() {
            return;
        }
        let web_event = event.data().as_web_event();
        let point = DragMovePoint {
            horizontal_client_position: f64::from(web_event.client_x()),
            vertical_client_position: f64::from(web_event.client_y()),
        };
        if let Some(mut drag_draft) = drag_draft {
            let square_distance = drag_draft.compute_square_distance(point);
            let touch_input = drag_draft.touch_input;
            let threshold = if touch_input {
                TOUCH_CANCEL_THRESHOLD_PIXELS
            } else {
                DRAG_MOVEMENT_THRESHOLD_PIXELS
            };
            let movement = square_distance > threshold * threshold;
            let pointer_change = drag_draft.pointer_identity != web_event.pointer_id();
            if pointer_change || (touch_input && movement) {
                cancel_long_press();
                return;
            }
            drag_draft.last_cursor_horizontal_position = point.horizontal_client_position;
            drag_draft.last_cursor_vertical_position = point.vertical_client_position;
            if !movement {
                PENDING_DRAG.with(|cell| *cell.borrow_mut() = Some(drag_draft));
                return;
            }
            if !start_drag(dragging_slot, drop_target_tile, drag_follower, drag_draft) {
                return;
            }
        }
        LATEST_DRAG_MOVE.with(|cell| cell.set(Some(point)));
        let frame_request_state = DRAG_ANIMATION_FRAME_HANDLE.with(|cell| cell.get().is_some());
        if frame_request_state {
            return;
        }
        let closure: DragAnimationFrameClosure = Closure::new(move |_timestamp: f64| {
            DRAG_ANIMATION_FRAME_HANDLE.with(|cell| cell.set(None));
            flush_drag_move(drop_target_tile, drag_follower, grid_identity);
        });
        let handle = request_animation_frame(&closure);
        DRAG_ANIMATION_FRAME_HANDLE.with(|cell| cell.set(Some(handle)));
        DRAG_ANIMATION_FRAME_CLOSURE.with(|cell| *cell.borrow_mut() = Some(closure));
    }
}

fn flush_drag_move(
    mut drop_target_tile: Signal<Option<DropTargetTile>>,
    mut drag_follower: Signal<Option<DragFollower>>,
    grid_identity: &'static str,
) {
    let Some(point) = LATEST_DRAG_MOVE.with(|cell| cell.take()) else {
        return;
    };
    let current_follower = drag_follower.read().clone();
    let follower = current_follower.map(|mut follower| {
        follower.set_cursor_position(
            point.horizontal_client_position,
            point.vertical_client_position,
        );
        follower
    });
    drag_follower.set(follower);
    let target_coordinate = maybe_target_coordinate(point);
    let target_tile = target_coordinate
        .map(|coordinate| DropTargetTile::from((grid_identity, coordinate)));
    let target_change = *drop_target_tile.read() != target_tile;
    if target_change {
        drop_target_tile.set(target_tile);
    }
}

fn maybe_target_coordinate(point: DragMovePoint) -> Option<Coordinate> {
    let cursor_point = CursorPoint::from((
        point.horizontal_client_position,
        point.vertical_client_position,
    ));
    let hit_test_point = HitTestPoint::from(cursor_point);
    let target_element = document().element_from_point(
        hit_test_point.horizontal_position(),
        hit_test_point.vertical_position(),
    );
    let source_grid = DRAG_SOURCE_GRID_ELEMENT.with(|cell| cell.borrow().clone());
    let target_tile = target_element
        .and_then(|element| resolve_ancestor(&element, ".grid-editor-tile"))
        .filter(|tile| resolve_ancestor(tile, ".editor-grid") == source_grid);
    target_tile
        .and_then(|tile| GridLayout::resolve_coordinates().nth(compute_neighbor_count(&tile)))
}

pub(crate) struct PointerUpArguments {
    pub(crate) dragging_slot: Signal<Option<DraggingSlot>>,
    pub(crate) drop_target_tile: Signal<Option<DropTargetTile>>,
    pub(crate) drag_follower: Signal<Option<DragFollower>>,
    pub(crate) move_handler: EventHandler<Range<Coordinate>>,
    pub(crate) select_handler: EventHandler<Coordinate>,
    pub(crate) grid_identity: &'static str,
}

pub(crate) fn compose_pointer_up(
    arguments: PointerUpArguments,
) -> impl FnMut(Event<PointerData>) + 'static {
    let PointerUpArguments {
        mut dragging_slot,
        mut drop_target_tile,
        mut drag_follower,
        move_handler,
        select_handler,
        grid_identity,
    } = arguments;
    move |_event: Event<PointerData>| {
        cancel_long_press();
        flush_drag_move(drop_target_tile, drag_follower, grid_identity);
        cancel_drag_animation_frame();
        let dragging_clone = *dragging_slot.read();
        let mut commit_state = false;
        let mut fallback_state = false;
        if let Some(drag_slot) = dragging_clone.as_ref()
            && drag_slot.grid_identity() == grid_identity
        {
            let drop_clone = *drop_target_tile.read();
            let valid_drop = drop_clone
                .filter(|drop| drop.grid_identity() == grid_identity)
                .filter(|drop| drop.coordinate() != drag_slot.coordinate());
            if let Some(drop) = valid_drop {
                let source_coordinate = drag_slot.coordinate();
                let target_coordinate = drop.coordinate();
                let grid_move = source_coordinate..target_coordinate;
                move_handler.call(grid_move);
                commit_state = true;
            } else {
                fallback_state = true;
            }
        }
        let movement = DRAG_MOVEMENT.with(|cell| cell.replace(false));
        PENDING_DRAG.with(|cell| *cell.borrow_mut() = None);
        remove_scroll_lock();
        if fallback_state
            && movement
            && let Some(drag_slot) = dragging_clone.as_ref()
        {
            let source_coordinate = drag_slot.coordinate();
            select_handler.call(source_coordinate);
        }
        if movement || commit_state {
            CLICK_SUPPRESSION_STATE.with(|cell| cell.set(true));
            DOUBLE_CLICK_SUPPRESSION_STATE.with(|cell| cell.set(true));
        }
        dragging_slot.set(None);
        drop_target_tile.set(None);
        drag_follower.set(None);
    }
}

pub(crate) fn compose_pointer_cancellation(
    mut dragging_slot: Signal<Option<DraggingSlot>>,
    mut drop_target_tile: Signal<Option<DropTargetTile>>,
    mut drag_follower: Signal<Option<DragFollower>>,
) -> impl FnMut(Event<PointerData>) + 'static {
    move |_event: Event<PointerData>| {
        reset();
        dragging_slot.set(None);
        drop_target_tile.set(None);
        drag_follower.set(None);
    }
}

pub(crate) fn lost_pointer_capture(
    mut dragging_slot: Signal<Option<DraggingSlot>>,
    mut drop_target_tile: Signal<Option<DropTargetTile>>,
    mut drag_follower: Signal<Option<DragFollower>>,
) -> impl FnMut(Event<PointerData>) + 'static {
    move |_event: Event<PointerData>| {
        reset();
        dragging_slot.set(None);
        drop_target_tile.set(None);
        drag_follower.set(None);
    }
}

pub(crate) fn compose_click(
    select_handler: EventHandler<Coordinate>,
    coordinate: Coordinate,
) -> impl FnMut(Event<MouseData>) + 'static {
    move |_event: Event<MouseData>| {
        let click_suppression = CLICK_SUPPRESSION_STATE
            .with(|suppression_state| suppression_state.replace(false));
        if click_suppression {
            return;
        }
        select_handler.call(coordinate);
    }
}

pub(crate) fn double_click(
    activate_handler: EventHandler<Coordinate>,
    coordinate: Coordinate,
) -> impl FnMut(Event<MouseData>) + 'static {
    move |_event: Event<MouseData>| {
        let click_suppression = DOUBLE_CLICK_SUPPRESSION_STATE
            .with(|suppression_state| suppression_state.replace(false));
        if click_suppression {
            return;
        }
        activate_handler.call(coordinate);
    }
}
