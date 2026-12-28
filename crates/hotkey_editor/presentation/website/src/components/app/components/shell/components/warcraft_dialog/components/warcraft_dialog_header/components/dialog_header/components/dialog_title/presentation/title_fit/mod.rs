use crate::services::browser_page::window;
use crate::services::rejection::report_rejection;
use wasm_bindgen::JsCast;
use wasm_bindgen::closure::Closure;

pub(super) struct TitleFit {
    observer: web_sys::ResizeObserver,
    _resize_handler: Closure<dyn FnMut()>,
}

impl From<web_sys::HtmlElement> for TitleFit {
    fn from(title: web_sys::HtmlElement) -> Self {
        let header = title.parent_element().expect("a header contains the title");
        let observed_header = header.clone();
        let mut fitted_header_width: i32 = -1;
        let resize_handler = move || {
            let header_width = observed_header.client_width();
            if header_width == fitted_header_width {
                return;
            }
            fitted_header_width = header_width;
            Self::resize_title(&title);
        };
        let boxed_callback: Box<dyn FnMut()> = Box::new(resize_handler);
        let closure = Closure::wrap(boxed_callback);
        let callback = closure.as_ref().unchecked_ref();
        let observer = web_sys::ResizeObserver::new(callback);
        let observer = observer.expect("the callback is a function");
        observer.observe(&header);
        Self {
            observer,
            _resize_handler: closure,
        }
    }
}

impl TitleFit {
    fn resize_title(title: &web_sys::HtmlElement) {
        let style = title.style();
        report_rejection(style.remove_property("font-size"));
        let room = title.client_width();
        let content_width = title.scroll_width();
        if content_width <= room || room <= 0 {
            return;
        }
        let computed_style = window().get_computed_style(title);
        let computed_style = computed_style.expect("the title is an element of the page");
        let computed_style = computed_style.expect("the page is displayed");
        let token_size = computed_style.get_property_value("font-size");
        let token_size = token_size.expect("a computed style is readable");
        let token_pixels: f64 = token_size
            .trim_end_matches("px")
            .parse()
            .expect("a computed size is a number of pixels");
        let room_pixels = f64::from(room);
        let content_pixels = f64::from(content_width);
        let fitted_pixels = token_pixels * room_pixels / content_pixels;
        let fitted_size = format!("{fitted_pixels:.2}px");
        report_rejection(style.set_property("font-size", &fitted_size));
    }
}

impl Drop for TitleFit {
    fn drop(&mut self) {
        self.observer.disconnect();
    }
}
