use super::model::ToastModel;
use dioxus::prelude::{spawn, use_effect};
use toast_application::announcement::lifetime::Lifetime;

pub fn use_toast_dismissal(props: &ToastModel) {
    let identifier = props.record.identifier();
    let lifetime = props.record.lifetime();
    let remove_handler = props.remove_handler;
    use_effect(move || {
        let Lifetime::Limit { duration } = lifetime else {
            return;
        };
        spawn(async move {
            gloo_timers::future::sleep(duration).await;
            remove_handler.call(identifier);
        });
    });
}
