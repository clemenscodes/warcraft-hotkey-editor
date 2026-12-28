use crate::services::rejection::report_rejection;
use wasm_bindgen::JsCast;
use wasm_bindgen::closure::Closure;

pub(crate) struct PassiveInputListeners {
    target: web_sys::EventTarget,
    registrations: Vec<ListenerRegistration>,
}

struct ListenerRegistration {
    event_type: &'static str,
    callback: Closure<dyn FnMut(web_sys::Event)>,
}

impl From<&web_sys::Element> for PassiveInputListeners {
    fn from(target: &web_sys::Element) -> Self {
        let event_target: &web_sys::EventTarget = target.as_ref();
        Self {
            target: event_target.clone(),
            registrations: Vec::new(),
        }
    }
}

impl PassiveInputListeners {
    pub(crate) fn listen(
        &mut self,
        event_type: &'static str,
        handler: impl FnMut(web_sys::Event) + 'static,
    ) {
        let boxed_handler: Box<dyn FnMut(web_sys::Event)> = Box::new(handler);
        let callback = Closure::wrap(boxed_handler);
        let options = web_sys::AddEventListenerOptions::new();
        options.set_passive(true);
        let function = callback.as_ref().unchecked_ref();
        let additional_count = self
            .target
            .add_event_listener_with_callback_and_add_event_listener_options(
                event_type, function, &options,
            );
        report_rejection(additional_count);
        let registration = ListenerRegistration {
            event_type,
            callback,
        };
        self.registrations.push(registration);
    }
}

impl Drop for PassiveInputListeners {
    fn drop(&mut self) {
        for registration in &self.registrations {
            let function = registration.callback.as_ref().unchecked_ref();
            report_rejection(
                self.target
                    .remove_event_listener_with_callback(registration.event_type, function),
            );
        }
    }
}
