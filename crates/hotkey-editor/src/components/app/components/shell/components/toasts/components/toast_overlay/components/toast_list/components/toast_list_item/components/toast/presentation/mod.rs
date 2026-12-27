use super::model::ToastModel;
use dioxus::prelude::{spawn, use_effect};
use toast_application::announcement::lifetime::Lifetime;

pub fn use_toast_auto_dismiss(props: &ToastModel) {
    let identifier = props.record.identifier();
    let lifetime = props.record.lifetime();
    let on_remove = props.on_remove;
    use_effect(move || {
        let Lifetime::Limit { duration } = lifetime else {
            return;
        };
        spawn(async move {
            gloo_timers::future::sleep(duration).await;
            on_remove.call(identifier);
        });
    });
}
