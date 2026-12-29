use crate::services::browser_page::document;
use crate::services::browser_page::window;
use crate::services::rejection::report_rejection;
use std::cell::{Cell, RefCell};
use wasm_bindgen::JsCast;
use wasm_bindgen::closure::Closure;

pub(crate) const DRAG_MOVEMENT_THRESHOLD_PIXELS: f64 = 4.0;
pub(crate) const TOUCH_CANCEL_THRESHOLD_PIXELS: f64 = 12.0;
pub(crate) const LONG_PRESS_MILLISECONDS: i32 = 300;

#[derive(Clone, Copy)]
pub(crate) struct DragOrigin {
    pub(crate) cursor_horizontal_position: f64,
    pub(crate) cursor_vertical_position: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct DragMovePoint {
    pub(crate) horizontal_client_position: f64,
    pub(crate) vertical_client_position: f64,
}

use crate::services::drag_state::DragFollowerVisual;
use hotkey_editor_application::coordinate::Coordinate;

pub(crate) struct PendingDragData {
    pub(crate) origin: DragOrigin,
    pub(crate) grid_identity: &'static str,
    pub(crate) coordinate: Coordinate,
    pub(crate) visual: DragFollowerVisual,
    pub(crate) horizontal_click_offset: f64,
    pub(crate) vertical_click_offset: f64,
    pub(crate) tile_width: f64,
    pub(crate) tile_height: f64,
    pub(crate) tile_element: web_sys::Element,
    pub(crate) grid_element: web_sys::Element,
    pub(crate) pointer_identity: i32,
    pub(crate) last_cursor_horizontal_position: f64,
    pub(crate) last_cursor_vertical_position: f64,
    pub(crate) touch_input: bool,
}

impl PendingDragData {
    pub(crate) fn compute_square_distance(&self, point: DragMovePoint) -> f64 {
        let horizontal_delta = point.horizontal_client_position
            - self.origin.cursor_horizontal_position;
        let vertical_delta = point.vertical_client_position - self.origin.cursor_vertical_position;
        horizontal_delta * horizontal_delta + vertical_delta * vertical_delta
    }
}

pub(crate) type TouchScrollLock = Closure<dyn FnMut(web_sys::Event)>;
pub(crate) type DragAnimationFrameClosure = Closure<dyn FnMut(f64)>;
thread_local! {
    pub(crate) static CLICK_SUPPRESSION_STATE: Cell<bool> = const { Cell::new(false) };

    pub(crate) static DOUBLE_CLICK_SUPPRESSION_STATE: Cell<bool> = const {
        Cell::new(false)
    };

    pub(crate) static DRAG_MOVEMENT: Cell<bool> = const { Cell::new(false) };

    pub(crate) static PENDING_DRAG: RefCell<Option<PendingDragData>> = const {
        RefCell::new(None)
    };

    pub(crate) static DRAG_SOURCE_GRID_ELEMENT: RefCell<Option<web_sys::Element>> = const {
        RefCell::new(None)
    };

    pub(crate) static TOUCH_START_STATE: Cell<bool> = const { Cell::new(false) };

    pub(crate) static TOUCH_LONG_PRESS_TIMER_IDENTITY: Cell<Option<i32>> = const {
        Cell::new(None)
    };

    pub(crate) static TOUCH_LONG_PRESS_CLOSURE: RefCell<Option<Closure<dyn FnMut()>>> = const {
        RefCell::new(None)
    };

    pub(crate) static TOUCH_SCROLL_LOCK: RefCell<Option<TouchScrollLock>> = const {
        RefCell::new(None)
    };

    pub(crate) static LATEST_DRAG_MOVE: Cell<Option<DragMovePoint>> = const { Cell::new(None) };

    pub(crate) static DRAG_ANIMATION_FRAME_HANDLE: Cell<Option<i32>> = const { Cell::new(None) };

    pub(crate) static DRAG_ANIMATION_FRAME_CLOSURE: RefCell<Option<DragAnimationFrameClosure>> = const {
        RefCell::new(None)
    };
}

pub(crate) fn cancel_long_press() {
    if let Some(identity) = TOUCH_LONG_PRESS_TIMER_IDENTITY.with(|cell| cell.replace(None)) {
        let window = window();
        window.clear_timeout_with_handle(identity);
    }
    TOUCH_LONG_PRESS_CLOSURE.with(|cell| cell.borrow_mut().take());
}

pub(crate) fn install_scroll_lock() {
    remove_scroll_lock();
    let callback = Closure::<dyn FnMut(web_sys::Event)>::new(|event: web_sys::Event| {
        event.prevent_default();
    });
    let options = web_sys::AddEventListenerOptions::new();
    options.set_capture(true);
    options.set_passive(false);
    let registration = document().add_event_listener_with_callback_and_add_event_listener_options(
        "touchmove",
        callback.as_ref().unchecked_ref(),
        &options,
    );
    report_rejection(registration);
    TOUCH_SCROLL_LOCK.with(|cell| *cell.borrow_mut() = Some(callback));
}

pub(crate) fn remove_scroll_lock() {
    let callback_option = TOUCH_SCROLL_LOCK.with(|cell| cell.borrow_mut().take());
    let Some(callback) = callback_option else {
        return;
    };
    let document = document();
    report_rejection(document.remove_event_listener_with_callback_and_bool(
        "touchmove",
        callback.as_ref().unchecked_ref(),
        true,
    ));
}

pub(crate) fn cancel_drag_animation_frame() {
    if let Some(handle) = DRAG_ANIMATION_FRAME_HANDLE.with(|cell| cell.replace(None)) {
        let window = window();
        report_rejection(window.cancel_animation_frame(handle));
    }
    LATEST_DRAG_MOVE.with(|cell| cell.set(None));
    DRAG_ANIMATION_FRAME_CLOSURE.with(|cell| cell.borrow_mut().take());
}

pub(crate) fn reset() {
    cancel_long_press();
    remove_scroll_lock();
    cancel_drag_animation_frame();
    TOUCH_START_STATE.with(|cell| cell.set(false));
    DRAG_MOVEMENT.with(|cell| cell.set(false));
    PENDING_DRAG.with(|cell| *cell.borrow_mut() = None);
    DRAG_SOURCE_GRID_ELEMENT.with(|cell| *cell.borrow_mut() = None);
    CLICK_SUPPRESSION_STATE.with(|cell| cell.set(false));
}
