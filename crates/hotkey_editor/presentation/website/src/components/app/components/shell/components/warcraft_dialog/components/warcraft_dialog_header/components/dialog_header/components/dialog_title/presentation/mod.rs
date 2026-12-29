mod title_fit;

use super::model::DialogTitleModel;
use dioxus::prelude::{EventHandler, MountedEvent, use_hook};
use dioxus::web::WebEventExt;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::presentation::Presentation;
use std::cell::RefCell;
use std::rc::Rc;
use title_fit::TitleFit;
use wasm_bindgen::JsCast;

pub(super) struct DialogTitlePresentation {
    pub(super) title: String,
    pub(super) mount_handler: EventHandler<MountedEvent>,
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
    let mount_handler = EventHandler::new(move |event: MountedEvent| {
        let title_element: web_sys::HtmlElement = event.data().as_web_event().unchecked_into();
        *title_fit.borrow_mut() = Some(TitleFit::from(title_element));
    });
    DialogTitlePresentation {
        title,
        mount_handler,
    }
}
