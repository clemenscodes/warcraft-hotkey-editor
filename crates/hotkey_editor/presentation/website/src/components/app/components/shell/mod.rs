pub mod components;
mod presentation;
mod style;

use crate::components::app::route::Route;
use crate::services::announcer::context::use_announcer_provider;
use components::footer::Footer;
use components::head::Head;
use components::header::Header;
use components::toasts::components::toast_overlay::ToastOverlay;
use dioxus::prelude::{Element, Outlet, component, dioxus_elements, rsx, use_callback};
use domain_driven_design_application::command::SynchronousCommandHandler;
use domain_driven_design_application::query::SynchronousQueryHandler;
use presentation::{ShellModel, use_shell};
use style::CLASS;
use toast_application::dismissal::Dismissal;
use toast_application::toast::Toast;
use toast_application::toast::identifier::Identifier;
use toast_application::toast::query::ToastQuery;
use tw_macro::assert_component;

#[component]
pub fn Shell() -> Element {
    let ShellModel { handle_key_press } = use_shell();
    let announcer = use_announcer_provider();
    let toast_list = announcer.resolve_query(ToastQuery);
    let toasts: Vec<Toast> = toast_list.into_iter().collect();
    let remove_handler = use_callback(move |identifier: Identifier| {
        let dismissal = Dismissal::from(identifier);
        announcer.dispatch_command(dismissal);
    });
    rsx! {
        Head {}
        div {
            class: CLASS,
            onkeydown: handle_key_press,
            Header {}
            Outlet::<Route> {}
            Footer {}
        }
        ToastOverlay {
            toasts,
            remove_handler,
        }
    }
}

assert_component!(Shell);
