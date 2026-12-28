use crate::services::browser_page::{request_animation_frame, window};
use crate::services::rejection::report_rejection;
use dioxus::html::input_data::MouseButton;
use dioxus::html::point_interaction::PointerInteraction;
use dioxus::prelude::{EventHandler, MountedEvent, PointerEvent, use_drop, use_hook};
use dioxus::web::WebEventExt;
use std::cell::RefCell;
use std::rc::Rc;
use wasm_bindgen::JsCast;
use wasm_bindgen::closure::Closure;

const DRAG_SCROLL_THRESHOLD_PIXELS: f64 = 5.0;
const MOMENTUM_DECAY_MILLISECONDS: f64 = 325.0;
const MOMENTUM_MINIMUM_VELOCITY: f64 = 0.02;
const MOMENTUM_MAXIMUM_VELOCITY: f64 = 4.0;
const MOMENTUM_VELOCITY_WEIGHT: f64 = 0.7;
const MOMENTUM_MINIMUM_LAUNCH_VELOCITY: f64 = 0.05;

type MomentumFrameLoop = Rc<RefCell<Option<Closure<dyn FnMut(f64)>>>>;

#[derive(Clone, Copy, Debug, PartialEq)]
struct PendingDragScroll {
    start_horizontal_client_position: f64,
    start_vertical_client_position: f64,
    start_scroll_left_side: f64,
    start_scroll_top: f64,
    pointer_identity: i32,
}

struct ViewportListener {
    viewport: web_sys::Element,
    click_closure: Closure<dyn FnMut(web_sys::Event)>,
    wheel_closure: Closure<dyn FnMut(web_sys::Event)>,
}

impl Drop for ViewportListener {
    fn drop(&mut self) {
        let click_callback = self.click_closure.as_ref().unchecked_ref();
        report_rejection(self.viewport.remove_event_listener_with_callback_and_bool(
            "click",
            click_callback,
            true,
        ));
        let wheel_callback = self.wheel_closure.as_ref().unchecked_ref();
        report_rejection(
            self.viewport
                .remove_event_listener_with_callback("wheel", wheel_callback),
        );
    }
}

#[derive(Default)]
struct DragScrollState {
    viewport_listener: Option<ViewportListener>,
    drag_draft: Option<PendingDragScroll>,
    drag_state: bool,
    click_suppression_state: bool,
    velocity_left_side: f64,
    velocity_top: f64,
    last_sample_time: f64,
    last_sample_scroll_left_side: f64,
    last_sample_scroll_top: f64,
    momentum_last_time: f64,
    momentum_frame: Option<i32>,
    momentum_loop: Option<MomentumFrameLoop>,
}

impl DragScrollState {
    fn resolve_viewport(&self) -> web_sys::Element {
        let viewport_listener = self.viewport_listener.as_ref();
        let viewport_listener = viewport_listener.expect("a mounted element takes the event");
        viewport_listener.viewport.clone()
    }

    fn reset_velocity_sample(&mut self, timestamp: f64, left_scroll: f64, scroll_top: f64) {
        self.velocity_left_side = 0.0;
        self.velocity_top = 0.0;
        self.last_sample_time = timestamp;
        self.last_sample_scroll_left_side = left_scroll;
        self.last_sample_scroll_top = scroll_top;
    }

    fn record_scroll_velocity(&mut self, timestamp: f64, left_scroll: f64, scroll_top: f64) {
        let duration = timestamp - self.last_sample_time;
        if duration <= 0.0 {
            return;
        }
        let instant_left_side = (left_scroll - self.last_sample_scroll_left_side) / duration;
        let instant_top = (scroll_top - self.last_sample_scroll_top) / duration;
        let previous_weight = MOMENTUM_VELOCITY_WEIGHT;
        let instant_weight = 1.0 - MOMENTUM_VELOCITY_WEIGHT;
        let blended_left_side = self.velocity_left_side * previous_weight
            + instant_left_side * instant_weight;
        let blended_top = self.velocity_top * previous_weight + instant_top * instant_weight;
        self.velocity_left_side = blended_left_side
            .clamp(-MOMENTUM_MAXIMUM_VELOCITY, MOMENTUM_MAXIMUM_VELOCITY);
        self.velocity_top = blended_top
            .clamp(-MOMENTUM_MAXIMUM_VELOCITY, MOMENTUM_MAXIMUM_VELOCITY);
        self.last_sample_time = timestamp;
        self.last_sample_scroll_left_side = left_scroll;
        self.last_sample_scroll_top = scroll_top;
    }

    fn launch_velocity(&self) -> f64 {
        self.velocity_left_side.hypot(self.velocity_top)
    }

    fn step_momentum(&mut self, timestamp: f64) -> bool {
        let viewport = self.resolve_viewport();
        let duration = timestamp - self.momentum_last_time;
        self.momentum_last_time = timestamp;
        let current_left_side = f64::from(viewport.scroll_left());
        let current_top = f64::from(viewport.scroll_top());
        let next_left_side = current_left_side + self.velocity_left_side * duration;
        let next_top = current_top + self.velocity_top * duration;
        viewport.scroll_to_with_x_and_y(next_left_side, next_top);
        let decay = (-duration / MOMENTUM_DECAY_MILLISECONDS).exp();
        self.velocity_left_side *= decay;
        self.velocity_top *= decay;
        let actual_left_side = f64::from(viewport.scroll_left());
        let actual_top = f64::from(viewport.scroll_top());
        let horizontal_progress = (actual_left_side - current_left_side).abs();
        let vertical_progress = (actual_top - current_top).abs();
        let progress = horizontal_progress + vertical_progress;
        let speed = self.launch_velocity();
        duration <= 0.0 || (speed >= MOMENTUM_MINIMUM_VELOCITY && progress >= 0.5)
    }

    fn stop_momentum(&mut self) {
        if let Some(handle) = self.momentum_frame.take() {
            let window = window();
            report_rejection(window.cancel_animation_frame(handle));
        }
        if let Some(loop_handle) = self.momentum_loop.take() {
            loop_handle.borrow_mut().take();
        }
    }

    fn suspend_snap(&self) {
        let viewport = self.resolve_viewport();
        let viewport_element: &web_sys::HtmlElement = viewport.unchecked_ref();
        let style = viewport_element.style();
        report_rejection(style.set_property("scroll-snap-type", "none"));
    }
}

fn request_momentum_frame(state: &Rc<RefCell<DragScrollState>>, frame_loop: &MomentumFrameLoop) {
    let borrowed_loop = frame_loop.borrow();
    let frame_closure = borrowed_loop.as_ref();
    let frame_closure = frame_closure.expect("the momentum has a closure for its frames");
    let handle = request_animation_frame(frame_closure);
    state.borrow_mut().momentum_frame = Some(handle);
}

pub(crate) struct DragScrollBindings {
    pub(crate) mount_handler: EventHandler<MountedEvent>,
    pub(crate) pointer_down_handler: EventHandler<PointerEvent>,
    pub(crate) pointer_move_handler: EventHandler<PointerEvent>,
    pub(crate) pointer_up_handler: EventHandler<PointerEvent>,
    pub(crate) pointer_cancellation_handler: EventHandler<PointerEvent>,
    pub(crate) capture_loss_handler: EventHandler<PointerEvent>,
}

pub(crate) fn use_drag_scroll() -> DragScrollBindings {
    let state = use_hook(|| Rc::new(RefCell::new(DragScrollState::default())));

    let drop_state = state.clone();
    use_drop(move || {
        let mut drop_state_guard = drop_state.borrow_mut();
        drop_state_guard.stop_momentum();
        drop_state_guard.viewport_listener = None;
    });

    let mounted_state = state.clone();
    let mount_handler = EventHandler::new(move |event: MountedEvent| {
        let viewport = event.data().as_web_event();
        let listener_state = mounted_state.clone();
        let click_closure = Closure::<dyn FnMut(web_sys::Event)>::new(
            move |click_event: web_sys::Event| {
                let mut drop_state_guard = listener_state.borrow_mut();
                if !drop_state_guard.click_suppression_state {
                    return;
                }
                drop_state_guard.click_suppression_state = false;
                click_event.stop_propagation();
                click_event.prevent_default();
            },
        );
        let listener_options = web_sys::AddEventListenerOptions::new();
        listener_options.set_capture(true);
        let callback = click_closure.as_ref().unchecked_ref();
        let viewport_registration = viewport
            .add_event_listener_with_callback_and_add_event_listener_options(
                "click",
                callback,
                &listener_options,
            );
        report_rejection(viewport_registration);
        let wheel_state = mounted_state.clone();
        let wheel_closure = Closure::<dyn FnMut(web_sys::Event)>::new(
            move |_event: web_sys::Event| {
                wheel_state.borrow_mut().stop_momentum();
            },
        );
        let wheel_options = web_sys::AddEventListenerOptions::new();
        wheel_options.set_passive(true);
        let wheel_callback = wheel_closure.as_ref().unchecked_ref();
        let wheel_registration = viewport
            .add_event_listener_with_callback_and_add_event_listener_options(
                "wheel",
                wheel_callback,
                &wheel_options,
            );
        report_rejection(wheel_registration);
        mounted_state.borrow_mut().viewport_listener = Some(ViewportListener {
            viewport,
            click_closure,
            wheel_closure,
        });
    });

    let down_state = state.clone();
    let pointer_down_handler = EventHandler::new(move |event: PointerEvent| {
        let web_event = event.data().as_web_event();
        let pointer_type = web_event.pointer_type();
        if pointer_type != "mouse" {
            return;
        }
        let trigger_button = event.data().trigger_button();
        if trigger_button != Some(MouseButton::Primary) {
            return;
        }
        let mut drop_state_guard = down_state.borrow_mut();
        drop_state_guard.stop_momentum();
        let viewport = drop_state_guard.resolve_viewport();
        let start_horizontal_client_position = f64::from(web_event.client_x());
        let start_vertical_client_position = f64::from(web_event.client_y());
        let start_scroll_left_side = f64::from(viewport.scroll_left());
        let start_scroll_top = f64::from(viewport.scroll_top());
        let pointer_identity = web_event.pointer_id();
        let drag_draft = PendingDragScroll {
            start_horizontal_client_position,
            start_vertical_client_position,
            start_scroll_left_side,
            start_scroll_top,
            pointer_identity,
        };
        drop_state_guard.drag_draft = Some(drag_draft);
        drop_state_guard.drag_state = false;
        drop_state_guard.click_suppression_state = false;
    });

    let move_state = state.clone();
    let pointer_move_handler = EventHandler::new(move |event: PointerEvent| {
        let mut drop_state_guard = move_state.borrow_mut();
        let Some(drag_draft) = drop_state_guard.drag_draft else {
            return;
        };
        let viewport = drop_state_guard.resolve_viewport();
        let web_event = event.data().as_web_event();
        let current_pointer_identity = web_event.pointer_id();
        if current_pointer_identity != drag_draft.pointer_identity {
            return;
        }
        let event_timestamp = web_event.time_stamp();
        let horizontal_client_cursor = f64::from(web_event.client_x());
        let vertical_client_cursor = f64::from(web_event.client_y());
        let horizontal_delta = horizontal_client_cursor
            - drag_draft.start_horizontal_client_position;
        let vertical_delta = vertical_client_cursor - drag_draft.start_vertical_client_position;
        if !drop_state_guard.drag_state {
            let square_distance = horizontal_delta * horizontal_delta
                + vertical_delta * vertical_delta;
            let square_threshold = DRAG_SCROLL_THRESHOLD_PIXELS * DRAG_SCROLL_THRESHOLD_PIXELS;
            if square_distance <= square_threshold {
                return;
            }
            let pointer_identity = drag_draft.pointer_identity;
            if viewport.set_pointer_capture(pointer_identity).is_err() {
                return;
            }
            drop_state_guard.drag_state = true;
            drop_state_guard.click_suppression_state = true;
            let start_scroll_left_side = drag_draft.start_scroll_left_side;
            let start_scroll_top = drag_draft.start_scroll_top;
            drop_state_guard.reset_velocity_sample(
                event_timestamp,
                start_scroll_left_side,
                start_scroll_top,
            );
            drop_state_guard.suspend_snap();
        }
        let target_scroll_left_side = drag_draft.start_scroll_left_side - horizontal_delta;
        let target_scroll_top = drag_draft.start_scroll_top - vertical_delta;
        viewport.scroll_to_with_x_and_y(target_scroll_left_side, target_scroll_top);
        drop_state_guard.record_scroll_velocity(
            event_timestamp,
            target_scroll_left_side,
            target_scroll_top,
        );
    });

    let up_state = state.clone();
    let pointer_up_handler = EventHandler::new(move |event: PointerEvent| {
        let mut drop_state_guard = up_state.borrow_mut();
        let previous_drag_state = drop_state_guard.drag_state;
        let drag_draft = drop_state_guard.drag_draft;
        if previous_drag_state && let Some(drag_draft) = drag_draft {
            let viewport = drop_state_guard.resolve_viewport();
            let pointer_identity = drag_draft.pointer_identity;
            report_rejection(viewport.release_pointer_capture(pointer_identity));
        }
        drop_state_guard.drag_draft = None;
        drop_state_guard.drag_state = false;
        if !previous_drag_state {
            return;
        }
        let launch_velocity = drop_state_guard.launch_velocity();
        if launch_velocity < MOMENTUM_MINIMUM_LAUNCH_VELOCITY {
            return;
        }
        let web_event = event.data().as_web_event();
        let release_timestamp = web_event.time_stamp();
        drop_state_guard.momentum_last_time = release_timestamp;
        drop(drop_state_guard);

        let frame_loop: MomentumFrameLoop = Rc::new(RefCell::new(None));
        let closure_state = up_state.clone();
        let closure_loop = frame_loop.clone();
        let frame_closure = Closure::<dyn FnMut(f64)>::new(move |timestamp: f64| {
            let momentum_continuation = closure_state.borrow_mut().step_momentum(timestamp);
            if !momentum_continuation {
                closure_state.borrow_mut().stop_momentum();
                return;
            }
            request_momentum_frame(&closure_state, &closure_loop);
        });
        *frame_loop.borrow_mut() = Some(frame_closure);
        request_momentum_frame(&up_state, &frame_loop);
        up_state.borrow_mut().momentum_loop = Some(frame_loop);
    });

    let cancel_state = state.clone();
    let pointer_cancellation_handler = EventHandler::new(move |_event: PointerEvent| {
        let mut drop_state_guard = cancel_state.borrow_mut();
        drop_state_guard.drag_draft = None;
        drop_state_guard.drag_state = false;
        drop_state_guard.click_suppression_state = false;
        drop_state_guard.stop_momentum();
    });

    let lost_state = state.clone();
    let capture_loss_handler = EventHandler::new(move |_event: PointerEvent| {
        let mut drop_state_guard = lost_state.borrow_mut();
        drop_state_guard.drag_draft = None;
        drop_state_guard.drag_state = false;
    });

    DragScrollBindings {
        mount_handler,
        pointer_down_handler,
        pointer_move_handler,
        pointer_up_handler,
        pointer_cancellation_handler,
        capture_loss_handler,
    }
}
