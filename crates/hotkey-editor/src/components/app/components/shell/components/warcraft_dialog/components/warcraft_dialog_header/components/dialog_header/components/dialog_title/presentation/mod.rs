mod title_fit;

use super::model::DialogTitleModel;
use dioxus::prelude::{EventHandler, MountedEvent, use_hook};
use dioxus::web::WebEventExt;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::presentation::Presentation;
use std::cell::RefCell;
use std::rc::Rc;
use title_fit::TitleFit;
use wasm_bindgen::JsCast;

pub(super) struct DialogTitlePresentation {
    pub(super) title: String,
    pub(super) on_mount: EventHandler<MountedEvent>,
}

impl Layer for DialogTitlePresentation {
    type Layer = PresentationLayer;
}

impl Presentation for DialogTitlePresentation {
    type Model = DialogTitleModel;
}

pub(super) fn use_dialog_title(props: &DialogTitleModel) -> DialogTitlePresentation {
    let title = props.title.clone();
    let title_fit = use_hook(|| Rc::new(RefCell::new(None::<TitleFit>)));
    let on_mount = EventHandler::new(move |event: MountedEvent| {
        let Some(element) = event.data().try_as_web_event() else {
            return;
        };
        let Ok(title_element) = element.dyn_into::<web_sys::HtmlElement>() else {
            return;
        };
        match TitleFit::try_from(title_element) {
            Ok(fit) => *title_fit.borrow_mut() = Some(fit),
            Err(error) => dioxus::logger::tracing::error!("title: {error}"),
        }
    });
    DialogTitlePresentation { title, on_mount }
}
