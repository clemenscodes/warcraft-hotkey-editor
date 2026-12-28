mod edge;
mod passive_input_listeners;
mod window;

pub(crate) use edge::PagerEdge;
pub(crate) use window::{PagerAnchor, PagerWindow, RosterSlot};

use gloo_timers::callback::Timeout;
use passive_input_listeners::PassiveInputListeners;
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use wasm_bindgen::JsCast;
use wasm_bindgen::closure::Closure;

const SETTLE_DELAY_MILLISECONDS: u32 = 400;
const NEAR_EDGE_SCREENS: f64 = 2.0;
pub(crate) struct PagerCallbacks {
    settle_handler: Box<dyn Fn(usize)>,
    scroll_handler: Box<dyn Fn(f64)>,
    near_edge_handler: Box<dyn Fn(PagerEdge)>,
}

impl<Settle, Scroll, NearEdge> From<(Settle, Scroll, NearEdge)> for PagerCallbacks
where
    Settle: Fn(usize) + 'static,
    Scroll: Fn(f64) + 'static,
    NearEdge: Fn(PagerEdge) + 'static,
{
    fn from(
        (settle_handler, scroll_handler, near_edge_handler): (Settle, Scroll, NearEdge),
    ) -> Self {
        Self {
            settle_handler: Box::new(settle_handler),
            scroll_handler: Box::new(scroll_handler),
            near_edge_handler: Box::new(near_edge_handler),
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
    top_card_mark: RefCell<Option<TopCardMark>>,
}

#[derive(Clone, Debug, PartialEq)]
struct TopCardMark {
    card: web_sys::Element,
    top_offset: f64,
}

#[derive(Clone, Debug, PartialEq)]
struct AnchorCard {
    card: web_sys::Element,
    top_offset: f64,
}

pub(crate) struct SnapPager {
    container: web_sys::Element,
    card_selector: &'static str,
    state: Rc<PagerState>,
    _listeners: PassiveInputListeners,
    resize_observer: web_sys::ResizeObserver,
    _resize_handler: Closure<dyn FnMut()>,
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
            (scroll_callbacks.scroll_handler)(moved_distance);
            let user_scroll_state = scroll_state.user_scroll.get()
                && scroll_state.anchor_card.borrow().is_none();
            if user_scroll_state {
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
        let boxed_resize_handler: Box<dyn FnMut()> = Box::new(move || {
            let anchor_card = resize_state.anchor_card.borrow().clone();
            let Some(anchor_card) = anchor_card else {
                return;
            };
            Self::align_card(&resize_container, &resize_state, &anchor_card);
        });
        let resize_handler = Closure::wrap(boxed_resize_handler);
        let resize_callback = resize_handler.as_ref().unchecked_ref();
        let resize_observer = web_sys::ResizeObserver::new(resize_callback);
        let resize_observer = resize_observer.expect("the callback is a function");
        resize_observer.observe(&container);
        container
            .first_element_child()
            .iter()
            .for_each(|track| resize_observer.observe(track));

        Self {
            container,
            card_selector,
            state,
            _listeners: listeners,
            resize_observer,
            _resize_handler: resize_handler,
        }
    }

    fn report_near_edge(container: &web_sys::Element, callbacks: &PagerCallbacks) {
        let viewport_height = f64::from(container.client_height());
        let scroll_top = f64::from(container.scroll_top());
        let scroll_height = f64::from(container.scroll_height());
        let near_distance = viewport_height * NEAR_EDGE_SCREENS;
        let distance_below = scroll_height - viewport_height - scroll_top;
        if scroll_top < near_distance {
            (callbacks.near_edge_handler)(PagerEdge::Start);
        }
        if distance_below < near_distance {
            (callbacks.near_edge_handler)(PagerEdge::End);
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
        let settle_timer = Timeout::new(SETTLE_DELAY_MILLISECONDS, move || {
            if timer_state.touch_state.get() {
                return;
            }
            Self::nearest_card(&timer_container, card_selector)
                .into_iter()
                .for_each(|resting_card| (timer_callbacks.settle_handler)(resting_card));
        });
        *state.settle_timer.borrow_mut() = Some(settle_timer);
    }

    fn nearest_card(container: &web_sys::Element, card_selector: &str) -> Option<usize> {
        let pager_top = Self::resolve_content_top(container);
        let cards = Self::resolve_cards(container, card_selector);
        let mut nearest_result: Option<NearestCard> = None;
        for (index, card) in cards.iter().enumerate() {
            let card_top = card.get_bounding_client_rect().top();
            let distance = (card_top - pager_top).abs();
            let distance_advantage = nearest_result
                .is_none_or(|current_value| distance < current_value.distance);
            if distance_advantage {
                nearest_result = Some(NearestCard { index, distance });
            }
        }
        nearest_result.map(|card| card.index)
    }

    fn resolve_cards(container: &web_sys::Element, card_selector: &str) -> Vec<web_sys::Element> {
        let nodes = container.query_selector_all(card_selector);
        let nodes = nodes.expect("the selector is valid");
        (0..nodes.length())
            .filter_map(|index| nodes.item(index))
            .map(JsCast::unchecked_into)
            .collect()
    }

    fn resolve_content_top(container: &web_sys::Element) -> f64 {
        let container_top = container.get_bounding_client_rect().top();
        let border_top = f64::from(container.client_top());
        container_top + border_top
    }

    pub(crate) fn resolve_top_offset(&self, index: usize) -> Option<f64> {
        let cards = Self::resolve_cards(&self.container, self.card_selector);
        let pager_top = Self::resolve_content_top(&self.container);
        cards
            .get(index)
            .map(|card| card.get_bounding_client_rect().top() - pager_top)
    }

    pub(crate) fn align(&self, index: usize, top_offset: f64) -> bool {
        let cards = Self::resolve_cards(&self.container, self.card_selector);
        let anchor_card = cards
            .get(index)
            .cloned()
            .map(|card| AnchorCard { card, top_offset });
        let anchor_card = anchor_card.inspect(|anchor_card| {
            Self::align_card(&self.container, &self.state, anchor_card);
            *self.state.anchor_card.borrow_mut() = Some(anchor_card.clone());
        });
        anchor_card.is_some()
    }

    pub(crate) fn mark_top_card(&self) {
        let cards = Self::resolve_cards(&self.container, self.card_selector);
        let pager_top = Self::resolve_content_top(&self.container);
        let top_card = Self::nearest_card(&self.container, self.card_selector)
            .and_then(|index| cards.into_iter().nth(index));
        let mark = top_card.map(|card| {
            let top_offset = card.get_bounding_client_rect().top() - pager_top;
            TopCardMark { card, top_offset }
        });
        *self.state.top_card_mark.borrow_mut() = mark;
    }

    pub(crate) fn align_top_card(&self) {
        let Some(mark) = self.state.top_card_mark.borrow_mut().take() else {
            return;
        };
        let card_top = mark.card.get_bounding_client_rect().top();
        let current_offset = card_top - Self::resolve_content_top(&self.container);
        if (current_offset - mark.top_offset).abs() >= 1.0 {
            let mark_card = AnchorCard {
                card: mark.card.clone(),
                top_offset: mark.top_offset,
            };
            Self::align_card(&self.container, &self.state, &mark_card);
        }
        let scroll_top = f64::from(self.container.scroll_top());
        self.state.last_scroll_top.set(scroll_top);
    }

    fn align_card(container: &web_sys::Element, state: &PagerState, anchor_card: &AnchorCard) {
        let card_top = anchor_card.card.get_bounding_client_rect().top();
        let current_offset = card_top - Self::resolve_content_top(container);
        let scroll_top = f64::from(container.scroll_top());
        let target_scroll_top = scroll_top + current_offset - anchor_card.top_offset;
        let scroll_pixels = ScrollPixels::from(target_scroll_top);
        container.set_scroll_top(scroll_pixels.pixels);
        let applied_scroll_top = f64::from(container.scroll_top());
        state.last_scroll_top.set(applied_scroll_top);
    }
}

impl Drop for SnapPager {
    fn drop(&mut self) {
        self.resize_observer.disconnect();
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
