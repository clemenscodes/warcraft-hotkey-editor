use crate::services::browser_page::resolve_media;
use crate::services::rejection::report_rejection;
use dioxus::prelude::{ReadableExt, Signal, WritableExt, use_hook, use_signal};
use std::rc::Rc;
use wasm_bindgen::JsCast;
use wasm_bindgen::closure::Closure;

const PAGER_MEDIA_QUERY: &str = "(max-width: 1919.98px)";
const LAPTOP_MEDIA_QUERY: &str = "(min-width: 1280px) and (max-width: 1919.98px)";

struct MediaQueryListener {
    query_list: web_sys::MediaQueryList,
    change_closure: Closure<dyn FnMut(web_sys::MediaQueryListEvent)>,
}

impl Drop for MediaQueryListener {
    fn drop(&mut self) {
        let callback = self.change_closure.as_ref().unchecked_ref();
        report_rejection(
            self.query_list
                .remove_event_listener_with_callback("change", callback),
        );
    }
}

pub(crate) fn use_pager_viewport() -> bool {
    let pager_viewport = use_media_query(PAGER_MEDIA_QUERY);
    *pager_viewport.read()
}

pub(crate) fn use_laptop_viewport() -> Signal<bool> {
    use_media_query(LAPTOP_MEDIA_QUERY)
}

fn use_media_query(query: &'static str) -> Signal<bool> {
    let mut matches_signal = use_signal(|| resolve_media(query).matches());

    use_hook(|| {
        let query_list = resolve_media(query);
        let change_closure = Closure::<dyn FnMut(web_sys::MediaQueryListEvent)>::new(
            move |event: web_sys::MediaQueryListEvent| {
                matches_signal.set(event.matches());
            },
        );
        let callback = change_closure.as_ref().unchecked_ref();
        report_rejection(query_list.add_event_listener_with_callback("change", callback));
        let listener = MediaQueryListener {
            query_list,
            change_closure,
        };
        Rc::new(listener)
    });

    matches_signal
}
