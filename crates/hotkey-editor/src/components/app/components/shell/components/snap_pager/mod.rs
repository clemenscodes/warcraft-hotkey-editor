mod pager_edge;
mod pager_window;
mod passive_input_listeners;

pub(crate) use pager_edge::PagerEdge;
pub(crate) use pager_window::{PagerAnchor, PagerWindow, RosterSlot};

use gloo_timers::callback::Timeout;
use passive_input_listeners::PassiveInputListeners;
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use wasm_bindgen::JsCast;
use wasm_bindgen::closure::Closure;

const SETTLE_QUIET_MS: u32 = 400;
const NEAR_EDGE_SCREENS: f64 = 2.0;
pub(crate) struct PagerCallbacks {
    on_settle: Box<dyn Fn(usize)>,
    on_scroll: Box<dyn Fn(f64)>,
    on_near_edge: Box<dyn Fn(PagerEdge)>,
}

impl<Settle, Scroll, NearEdge> From<(Settle, Scroll, NearEdge)> for PagerCallbacks
where
    Settle: Fn(usize) + 'static,
    Scroll: Fn(f64) + 'static,
    NearEdge: Fn(PagerEdge) + 'static,
{
    fn from((on_settle, on_scroll, on_near_edge): (Settle, Scroll, NearEdge)) -> Self {
        Self {
            on_settle: Box::new(on_settle),
            on_scroll: Box::new(on_scroll),
            on_near_edge: Box::new(on_near_edge),
        }
    }
}

#[derive(Debug, Default)]
struct PagerState {
    touch_state: Cell<bool>,
    settle_timer: RefCell<Option<Timeout>>,
    last_scroll_top: Cell<f64>,
    anchor_card: RefCell<Option<AnchorCard>>,
    user_scroll: Cell<bool>,
    mount_above_mark: RefCell<Option<MountAboveMark>>,
}

#[derive(Clone, Debug, PartialEq)]
struct MountAboveMark {
    card: web_sys::Element,
    offset_from_top: f64,
}

#[derive(Clone, Debug, PartialEq)]
struct AnchorCard {
    card: web_sys::Element,
    offset_from_top: f64,
}

pub(crate) struct SnapPager {
    container: web_sys::Element,
    card_selector: &'static str,
    state: Rc<PagerState>,
    _listeners: PassiveInputListeners,
    resize_observer: Option<web_sys::ResizeObserver>,
    _on_resize: Closure<dyn FnMut()>,
}

impl SnapPager {
    pub(crate) fn attach(
        container: web_sys::Element,
        card_selector: &'static str,
        callbacks: PagerCallbacks,
    ) -> Self {
        let state = Rc::new(PagerState::default());
        let scroll_top = container.scroll_top();
        state.last_scroll_top.set(f64::from(scroll_top));
        let callbacks = Rc::new(callbacks);
        let mut listeners = PassiveInputListeners::from(&container);

        let scroll_container = container.clone();
        let scroll_state = state.clone();
        let scroll_callbacks = callbacks.clone();
        listeners.listen("scroll", move |_event| {
            let scroll_top = f64::from(scroll_container.scroll_top());
            let moved_distance = scroll_top - scroll_state.last_scroll_top.get();
            scroll_state.last_scroll_top.set(scroll_top);
            (scroll_callbacks.on_scroll)(moved_distance);
            let user_driven =
                scroll_state.user_scroll.get() && scroll_state.anchor_card.borrow().is_none();
            if user_driven {
                Self::report_near_edge(&scroll_container, &scroll_callbacks);
            }
            Self::restart_settle(
                &scroll_container,
                card_selector,
                &scroll_state,
                &scroll_callbacks,
            );
        });

        let touch_start_state = state.clone();
        listeners.listen("touchstart", move |_event| {
            touch_start_state.touch_state.set(true);
            touch_start_state.user_scroll.set(true);
            touch_start_state.anchor_card.borrow_mut().take();
            touch_start_state.settle_timer.borrow_mut().take();
        });

        for user_input_type in ["keydown", "pointerdown", "wheel"] {
            let input_state = state.clone();
            listeners.listen(user_input_type, move |_event| {
                input_state.user_scroll.set(true);
                input_state.anchor_card.borrow_mut().take();
            });
        }

        for touch_end_type in ["touchend", "touchcancel"] {
            let end_container = container.clone();
            let end_state = state.clone();
            let end_callbacks = callbacks.clone();
            listeners.listen(touch_end_type, move |_event| {
                end_state.touch_state.set(false);
                Self::restart_settle(&end_container, card_selector, &end_state, &end_callbacks);
            });
        }

        let resize_container = container.clone();
        let resize_state = state.clone();
        let boxed_on_resize: Box<dyn FnMut()> = Box::new(move || {
            let anchor_card = resize_state.anchor_card.borrow().clone();
            let Some(anchor_card) = anchor_card else {
                return;
            };
            Self::place_card(&resize_container, &resize_state, &anchor_card);
        });
        let on_resize = Closure::wrap(boxed_on_resize);
        let resize_callback = on_resize.as_ref().unchecked_ref();
        let resize_observer = web_sys::ResizeObserver::new(resize_callback).ok();
        if let Some(observer) = resize_observer.as_ref() {
            observer.observe(&container);
            if let Some(track) = container.first_element_child() {
                observer.observe(&track);
            }
        }

        Self {
            container,
            card_selector,
            state,
            _listeners: listeners,
            resize_observer,
            _on_resize: on_resize,
        }
    }

    fn report_near_edge(container: &web_sys::Element, callbacks: &PagerCallbacks) {
        let viewport_height = f64::from(container.client_height());
        let scroll_top = f64::from(container.scroll_top());
        let scroll_height = f64::from(container.scroll_height());
        let near_distance = viewport_height * NEAR_EDGE_SCREENS;
        let distance_below = scroll_height - viewport_height - scroll_top;
        if scroll_top < near_distance {
            (callbacks.on_near_edge)(PagerEdge::Start);
        }
        if distance_below < near_distance {
            (callbacks.on_near_edge)(PagerEdge::End);
        }
    }

    fn restart_settle(
        container: &web_sys::Element,
        card_selector: &'static str,
        state: &Rc<PagerState>,
        callbacks: &Rc<PagerCallbacks>,
    ) {
        let timer_container = container.clone();
        let timer_state = state.clone();
        let timer_callbacks = callbacks.clone();
        let settle_timer = Timeout::new(SETTLE_QUIET_MS, move || {
            if timer_state.touch_state.get() {
                return;
            }
            let Some(resting_card) = Self::nearest_card(&timer_container, card_selector) else {
                return;
            };
            (timer_callbacks.on_settle)(resting_card);
        });
        *state.settle_timer.borrow_mut() = Some(settle_timer);
    }

    fn nearest_card(container: &web_sys::Element, card_selector: &str) -> Option<usize> {
        let pager_top = Self::content_top(container);
        let cards = Self::cards(container, card_selector);
        let mut nearest: Option<NearestCard> = None;
        for (index, card) in cards.iter().enumerate() {
            let card_top = card.get_bounding_client_rect().top();
            let distance = (card_top - pager_top).abs();
            let is_nearer = nearest.is_none_or(|current| distance < current.distance);
            if is_nearer {
                nearest = Some(NearestCard { index, distance });
            }
        }
        nearest.map(|card| card.index)
    }

    fn cards(container: &web_sys::Element, card_selector: &str) -> Vec<web_sys::Element> {
        let Ok(nodes) = container.query_selector_all(card_selector) else {
            return Vec::new();
        };
        (0..nodes.length())
            .filter_map(|index| nodes.item(index))
            .filter_map(|node| node.dyn_into::<web_sys::Element>().ok())
            .collect()
    }

    fn content_top(container: &web_sys::Element) -> f64 {
        let container_top = container.get_bounding_client_rect().top();
        let border_top = f64::from(container.client_top());
        container_top + border_top
    }

    fn top_card(&self) -> Option<usize> {
        Self::nearest_card(&self.container, self.card_selector)
    }

    pub(crate) fn offset_from_top(&self, index: usize) -> Option<f64> {
        let cards = Self::cards(&self.container, self.card_selector);
        let card = cards.get(index)?;
        let card_top = card.get_bounding_client_rect().top();
        let pager_top = Self::content_top(&self.container);
        Some(card_top - pager_top)
    }

    pub(crate) fn place(&self, index: usize, offset_from_top: f64) -> bool {
        let cards = Self::cards(&self.container, self.card_selector);
        let Some(card) = cards.get(index).cloned() else {
            return false;
        };
        let anchor_card = AnchorCard {
            card,
            offset_from_top,
        };
        Self::place_card(&self.container, &self.state, &anchor_card);
        *self.state.anchor_card.borrow_mut() = Some(anchor_card);
        true
    }

    pub(crate) fn begin_mount_above(&self) {
        let Some(index) = self.top_card() else {
            return;
        };
        let cards = Self::cards(&self.container, self.card_selector);
        let Some(card) = cards.get(index).cloned() else {
            return;
        };
        let card_top = card.get_bounding_client_rect().top();
        let offset_from_top = card_top - Self::content_top(&self.container);
        let mark = MountAboveMark {
            card,
            offset_from_top,
        };
        *self.state.mount_above_mark.borrow_mut() = Some(mark);
    }

    pub(crate) fn end_mount_above(&self) {
        let Some(mark) = self.state.mount_above_mark.borrow_mut().take() else {
            return;
        };
        let card_top = mark.card.get_bounding_client_rect().top();
        let current_offset = card_top - Self::content_top(&self.container);
        if (current_offset - mark.offset_from_top).abs() >= 1.0 {
            let kept_card = AnchorCard {
                card: mark.card.clone(),
                offset_from_top: mark.offset_from_top,
            };
            Self::place_card(&self.container, &self.state, &kept_card);
        }
        let scroll_top = f64::from(self.container.scroll_top());
        self.state.last_scroll_top.set(scroll_top);
    }

    fn place_card(container: &web_sys::Element, state: &PagerState, anchor_card: &AnchorCard) {
        let card_top = anchor_card.card.get_bounding_client_rect().top();
        let current_offset = card_top - Self::content_top(container);
        let scroll_top = f64::from(container.scroll_top());
        let placed_scroll_top = scroll_top + current_offset - anchor_card.offset_from_top;
        let scroll_pixels = ScrollPixels::from(placed_scroll_top);
        container.set_scroll_top(scroll_pixels.pixels);
        let applied_scroll_top = f64::from(container.scroll_top());
        state.last_scroll_top.set(applied_scroll_top);
    }
}

impl Drop for SnapPager {
    fn drop(&mut self) {
        if let Some(observer) = self.resize_observer.as_ref() {
            observer.disconnect();
        }
        self.state.settle_timer.borrow_mut().take();
    }
}

#[derive(Clone, Copy, Debug, PartialEq, PartialOrd, Default)]
struct NearestCard {
    index: usize,
    distance: f64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
struct ScrollPixels {
    pixels: i32,
}

impl From<f64> for ScrollPixels {
    fn from(scroll_top: f64) -> Self {
        let scroll_offset = scroll_top.round();
        Self {
            pixels: scroll_offset as i32,
        }
    }
}
