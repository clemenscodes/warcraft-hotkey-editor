use wasm_bindgen::JsCast;
use wasm_bindgen::closure::Closure;
use web_sys::{Document, Element, Event, HtmlElement, MediaQueryList, Window};

pub(crate) fn window() -> Window {
    web_sys::window().expect("the editor runs in the window of a browser")
}

pub(crate) fn document() -> Document {
    window().document().expect("the window has a document")
}

pub(crate) fn resolve_root_element() -> HtmlElement {
    let root = document().document_element();
    root.expect("the document has a root").unchecked_into()
}

pub(crate) fn resolve_media(query: &str) -> MediaQueryList {
    let query_list = window().match_media(query);
    let query_list = query_list.expect("the media query is valid");
    query_list.expect("a displayed page has media")
}

pub(crate) fn resolve_event_element(event: &Event) -> Element {
    let target = event.target().expect("a dispatched event has a target");
    target.unchecked_into()
}

pub(crate) fn resolve_ancestor(element: &Element, selector: &str) -> Option<Element> {
    element.closest(selector).expect("the selector is valid")
}

pub(crate) fn compute_neighbor_count(element: &Element) -> usize {
    let neighbor = element.previous_element_sibling();
    std::iter::successors(neighbor, Element::previous_element_sibling).count()
}

pub(crate) fn request_animation_frame(closure: &Closure<dyn FnMut(f64)>) -> i32 {
    let callback = closure.as_ref().unchecked_ref();
    let handle = window().request_animation_frame(callback);
    handle.expect("the callback is a function")
}
