pub mod components;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::components::app::tests::helper;
    use dioxus::prelude::{Element, Props, VirtualDom, component, rsx, use_callback, use_hook};
    use dioxus::web::Config;
    use dioxus::web::launch::launch_virtual_dom;
    use toast_application::announcement::lifetime::Lifetime;
    use wasm_bindgen::JsValue;
    use wasm_bindgen_test::wasm_bindgen_test;

    mod fixture {
        use super::*;
        use crate::services::announcer::context::use_announcer_provider;
        use components::toast_overlay::ToastOverlay;
        use domain_driven_design_application::command::SynchronousCommandHandler;
        use domain_driven_design_application::query::SynchronousQueryHandler;
        use std::time::Duration;
        use toast_application::announcement::Announcement;
        use toast_application::announcement::lifetime::Lifetime;
        use toast_application::announcement::status::Status;
        use toast_application::dismissal::Dismissal;
        use toast_application::toast::Toast;
        use toast_application::toast::identifier::Identifier;
        use toast_application::toast::query::ToastQuery;

        #[component]
        pub(super) fn AnnouncementPage(lifetime: Lifetime) -> Element {
            let announcer = use_announcer_provider();
            use_hook(|| {
                for status in [
                    Status::Success,
                    Status::Error,
                    Status::Warning,
                    Status::Information,
                ] {
                    let title = String::from("The keys are safe");
                    let description = Some(String::from("Nothing changes"));
                    announcer.dispatch_command(Announcement::from((
                        status,
                        title,
                        description,
                        lifetime,
                    )));
                }
            });
            let toasts: Vec<Toast> = announcer.resolve_query(ToastQuery).into_iter().collect();
            let remove_handler = use_callback(move |identifier: Identifier| {
                announcer.dispatch_command(Dismissal::from(identifier));
            });
            rsx! {
                ToastOverlay {
                    toasts,
                    remove_handler,
                }
            }
        }

        pub(super) const LIFETIME: Lifetime = Lifetime::Limit {
            duration: Duration::from_millis(100),
        };
    }

    #[wasm_bindgen_test]
    async fn a_toast_of_every_status_ends_by_its_button_or_its_lifetime() -> Result<(), JsValue> {
        for lifetime in [Lifetime::Permanence, fixture::LIFETIME] {
            let page = helper::compose_page().await?;
            let props = fixture::AnnouncementPageProps { lifetime };
            let application = VirtualDom::new_with_props(fixture::AnnouncementPage, props);
            launch_virtual_dom(application, Config::new().rootelement(page));
            helper::expect_element(".information-toast-card").await?;

            if lifetime == Lifetime::Permanence {
                for _ in helper::elements(".toast-close") {
                    helper::click(".toast-close").await?;
                }
            }

            helper::expect_absence(r#"[role="alertdialog"]"#).await?;
        }
        Ok(())
    }
}
